# Notifikasi, Grafik Beranda, Laporan Tahunan, Tampilan Bersih — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Add stored in-app + Web Push notifications, dashboard charts, a yearly report, and the "Bersih" visual style to Armada.

**Architecture:** Notifications are rows in `notifications` (per user, deduplicated by key). They are created either inside the request transaction (activity/shortage) or by an hourly reminder job (tax, stuck DO, old receivable). After a commit, the new rows are handed to a `PushSender` that delivers Web Push to the user's subscribed devices in a background task. Charts and the yearly report reuse `domain::reports` so their numbers always match the reports.

**Tech Stack:** existing Armada stack (Rust axum/sqlx, Vue 3/Vite/Tailwind v4). Adds: a pure-Rust Web Push crate (`sad-web-push`; fall back to `web-push` + OpenSSL only if it doesn't build), `chart.js` + `vue-chartjs`, and vite-plugin-pwa `injectManifest` mode.

**Spec:** `docs/superpowers/specs/2026-12-26-notifikasi-grafik-tahunan-design.md` (read with `PRD.md` and `CLAUDE.md`).

## Global Constraints

- All copy is Indonesian. Money is integer rupiah. "Today" is Asia/Jakarta (`state.today()`).
- Notification thresholds: tax stages at 30 / 7 / 0 days and overdue; stuck DO after **3 days** since the DO date; receivable at ≥ **30 days** and every further 30. Prune notifications older than **90 days**.
- Dedupe keys exactly: `tax:{id}:{d30|d7|d0|overdue}`, `order_stuck:{do_id}`, `receivable:{do_id}:{floor(age/30)}`, `shortage:{receipt_id}`. Activity has no key.
- Activity and shortage go to every user **except the actor**. Reminders go to every user.
- Push is optional: without `VAPID_PUBLIC_KEY`/`VAPID_PRIVATE_KEY`/`VAPID_SUBJECT`, push is off and the bell still works. Push must never fail or slow the request.
- Visual tokens (spec §5): bg `#F6F8F8`, card border `#E6EEED`, teal family `#0B4F4F #11696A #1A7F7F #2A9A98 #7FC9C0 #C4E6E1 #DCEFEC`. Glass = `rgba(255,255,255,.72)` + `blur(16px)` + white border, used only on the floating bottom nav, the sticky top header, and the bell.

## Review Focus

1. **Server restarts after several tax stages have passed**: only the latest applicable stage is created, not d30 + d7 + d0 at once. Test in Task 3 (`tax_stage_catch_up_creates_only_latest`).
2. **A user who deleted the app or revoked permission**: push answers 404/410 → the subscription is removed, and other devices still get pushes. Test in Task 4 (`gone_subscription_is_removed`).
3. **The hourly job running twice in the same hour or concurrently**: no duplicate notifications (unique index + `ON CONFLICT DO NOTHING`). Test in Task 3 (`check_is_idempotent`).
4. **A deleted DO/tax with an unread notification**: opening it must not crash. The link goes to a 404 page state, and the notification stays readable. Test in Task 1 (`notification_survives_deleted_target`).
5. **Previous month profit is 0 or negative**: the percentage change shows no NaN or ∞. Test in Task 8 (`percentChange` cases).

---

### Task 1: Notification storage and API

**Files:** Create `backend/migrations/0008_notifications.sql`, `backend/src/domain/notifications.rs`, `backend/src/api/notifications.rs`, `backend/tests/api_notifications.rs`. Modify `backend/src/domain/mod.rs`, `backend/src/api/mod.rs`.

**Schema:**
```sql
notifications(id BIGSERIAL PK, user_id BIGINT NOT NULL → users ON DELETE CASCADE, kind TEXT NOT NULL,
  dedupe_key TEXT NULL, title TEXT NOT NULL, body TEXT NOT NULL, url TEXT NOT NULL,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(), read_at TIMESTAMPTZ NULL)
UNIQUE INDEX (user_id, dedupe_key) WHERE dedupe_key IS NOT NULL
INDEX (user_id, id DESC)
push_subscriptions(id BIGSERIAL PK, user_id → users ON DELETE CASCADE, endpoint TEXT NOT NULL UNIQUE,
  p256dh TEXT NOT NULL, auth TEXT NOT NULL, user_agent TEXT, created_at TIMESTAMPTZ DEFAULT now())
```

**Interfaces (produces):**
- `pub struct NewNotification { kind: &'static str, dedupe_key: Option<String>, title: String, body: String, url: String }`
- `notifications::create_for(conn, recipients: &[i64], n: &NewNotification) -> AppResult<Vec<Notification>>`: inserts one row per recipient with `ON CONFLICT DO NOTHING` and returns only the rows actually created.
- `notifications::all_users_except(conn, actor: Option<i64>) -> AppResult<Vec<i64>>`
- `Notification { id, userId, kind, title, body, url, createdAt, readAt }` (camelCase JSON)
- Routes: `GET /api/notifications?before=&limit=` → `{items, unread}` (limit default 30, max 100, newest first, own rows only); `POST /api/notifications/{id}/read` (only own rows, else 404); `POST /api/notifications/read-all` → `{updated}`

- [ ] **Step 1: Failing tests** `api_notifications.rs`:
  - `create_for_dedupes_per_user`: two calls with key `"k"` for users [a, b] → the first returns 2 rows, the second 0. A call with `dedupe_key: None` always inserts.
  - `list_is_own_and_counts_unread`: user b cannot see a's rows. `unread` counts only `read_at IS NULL`.
  - `mark_read_and_read_all`: marking another user's id → 404. `read-all` sets every own row and returns the count.
  - `notification_survives_deleted_target` (Review Focus 4): a notification with url `/orders/999` is still listed and can be marked read.
  - `requires_login`: 401.
- [ ] **Step 2: Run** `cd backend && DATABASE_URL=postgres://armada:armada@localhost:5433/armada cargo test --test api_notifications`. Expected: FAIL.
- [ ] **Step 3: Implement** the migration, domain, and routes.
- [ ] **Step 4: Run** `cargo test`. Expected: all pass.
- [ ] **Step 5: Commit** `"notifications: storage, list, mark read"`

### Task 2: Activity and shortage notifications

**Files:** Modify `backend/src/api/orders.rs` (create), `backend/src/api/receipts.rs` (put), `backend/src/api/payments.rs` (create). Create `backend/src/domain/notify_text.rs` for the copy. Test: `backend/tests/api_notifications.rs`.

**Interfaces:** Consumes Task 1. Each handler, inside its transaction, calls `create_for(all_users_except(Some(me.id)), …)` and collects the created rows into `Vec<Notification>`, returned from the handler-internal helper so Task 4 can push them after commit.
- Copy, where actor = name, else email:
  - DO created: title `"DO baru {number}"`, body `"{actor} membuat DO untuk {customer} · {plate}"`, url `/orders/{id}`
  - Receipt created (first time only, not on edits): title `"Penerimaan {number}"`, body `"{actor} mencatat penerimaan dari {receiver}"`, url `/orders/{id}`. If it has a shortage, also send `kind:"shortage"`, key `shortage:{receipt_id}`, title `"Selisih barang {number}"`, body `"{n} barang kurang dari yang dikirim"`.
  - Payment created: title `"Pembayaran {number}"`, body `"{actor} mencatat {Rp amount} dari {customer}"`, url `/orders/{id}`

- [ ] **Step 1: Failing tests**:
  - `activity_goes_to_others_not_actor`: users a and b; a creates a DO → b has 1 `activity` row with title `"DO baru DO-2612-001"`, a has 0.
  - `receipt_edit_does_not_repeat_activity`: PUT receipt twice → b has 1 receipt activity.
  - `shortage_notifies_once`: receipt with 98/100 → b has a `shortage` row; a second PUT still with a shortage → still 1.
  - `payment_activity_has_amount`: the body contains `"Rp 2.000.000"`.
- [ ] **Step 2: Run** the tests. Expected: FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run** `cargo test`. Expected: all pass.
- [ ] **Step 5: Commit** `"notifications: activity and shortage"`

### Task 3: Hourly reminder job

**Files:** Create `backend/src/domain/reminders.rs`. Modify `backend/src/main.rs` (spawn), `backend/src/lib.rs` (export `run_reminders`). Test: `backend/tests/reminders.rs`.

**Interfaces:**
- `reminders::check(pool: &PgPool, today: NaiveDate) -> AppResult<Vec<Notification>>`: creates due reminders for all users and prunes notifications older than 90 days. Returns the created rows for pushing.
- `tax_stage(days_left: i64) -> Option<&'static str>`: `<0 → "overdue"`, `0 → "d0"`, `1..=7 → "d7"`, `8..=30 → "d30"`, else `None`. Only the current stage is created (Review Focus 1).
- Copy:
  - Tax: title `"Pajak {Jenis} {plate}"`, body by stage: `"jatuh tempo 30 hari lagi ({date})"` / `"7 hari lagi"` / `"jatuh tempo hari ini"` / `"sudah lewat {n} hari"`, url `/vehicles/{vid}`. For d7, use the actual day count: `"jatuh tempo {n} hari lagi ({date})"`.
  - Stuck DO: title `"{number} belum diterima"`, body `"Sudah {n} hari berangkat, penerimaan belum dicatat"`, url `/orders/{id}`. Applies when stored status is berangkat, there is no receipt, and `today - date > 3`.
  - Receivable: title `"Piutang {customer}"`, body `"{number} sudah {age} hari belum lunas: sisa {Rp}"`, url `/orders/{id}`. Applies when `age >= 30`, with key `receivable:{id}:{age/30}`.
- `main.rs`: `tokio::spawn` a loop that runs `check` at start and then every 3600 s (log errors, never crash). Push delivery comes in Task 4.

- [ ] **Step 1: Failing tests** (fixed `today`):
  - `tax_stage_table`: (31 → None), (30 → d30), (8 → d30), (7 → d7), (1 → d7), (0 → d0), (-1 → overdue).
  - `tax_stage_catch_up_creates_only_latest` (Review Focus 1): a tax due in 2 days, first check → exactly one row with key `tax:{id}:d7`.
  - `paid_tax_no_reminder`.
  - `stuck_order_after_3_days`: a departed DO dated 4 days ago → 1 row; dated 3 days ago → none; with a receipt → none.
  - `receivable_every_30_days`: receipt 30 days ago, unpaid → key `:1`; with `today` +30 → a new row `:2`.
  - `check_is_idempotent` (Review Focus 3): running `check` twice → the second returns an empty vec, and the total row count is unchanged.
  - `prunes_older_than_90_days`.
- [ ] **Step 2: Run** `cargo test --test reminders`. Expected: FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run** `cargo test`. Expected: all pass.
- [ ] **Step 5: Commit** `"notifications: hourly reminders for taxes, stuck DOs, old receivables"`

### Task 4: Web Push delivery and subscriptions

**Files:** Create `backend/src/push.rs`, `backend/src/api/push.rs`, `scripts/vapid-keys.sh`, `backend/tests/api_push.rs`. Modify `config.rs` (vapid fields), `state.rs` (`push: Arc<dyn PushSender>`), `main.rs`, `api/mod.rs`, the Task 2 handlers and the Task 3 loop (call `dispatch` after commit), `tests/common/mod.rs` (`RecordingPushSender`), `.env.example`, `compose.yaml`, `README.md`.

**Interfaces:**
- `#[async_trait] trait PushSender: Send + Sync { async fn send(&self, sub: &Subscription, payload: &str) -> PushResult }` with `PushResult::{Ok, Gone, Failed}`.
- `HttpPushSender` (VAPID, crate per Tech Stack), `NoopPushSender` (no VAPID config), and in tests `RecordingPushSender { sent: Mutex<Vec<(String /*endpoint*/, String /*payload*/)>>, gone: Mutex<HashSet<String>> }`.
- `push::dispatch(state: &AppState, created: Vec<Notification>)`: `tokio::spawn`s, loads the subscriptions of each recipient, and sends JSON `{"title","body","url","tag": "n{id}"}`. On `Gone` it deletes the subscription. Tests await it via `push::dispatch_now(&state, created).await` (same logic, not spawned).
- Routes: `GET /api/push/key` → `{publicKey: string|null}` (public, no login); `POST /api/push/subscriptions {endpoint, keys:{p256dh, auth}, userAgent?}` → 201 (upsert by endpoint, reassigned to the current user); `DELETE /api/push/subscriptions {endpoint}` → 204 (`DELETE` with a JSON body; or `POST /api/push/unsubscribe` if axum's extractor makes that awkward — record the choice in the ledger).
- `scripts/vapid-keys.sh`: prints `VAPID_PUBLIC_KEY=` and `VAPID_PRIVATE_KEY=` (base64url) using `openssl ecparam -name prime256v1`.

- [ ] **Step 1: Failing tests** `api_push.rs`:
  - `key_is_null_without_vapid`, and set when configured (Config with a test key).
  - `subscribe_and_receive`: b subscribes, a creates a DO, `dispatch_now` → recorder has 1 send to b's endpoint, and the payload JSON has `title == "DO baru DO-2612-001"` and `url == "/orders/1"`.
  - `gone_subscription_is_removed` (Review Focus 2): b has 2 endpoints and one is marked gone → after dispatch the gone row is deleted and the other still received the push.
  - `unsubscribe_removes`.
- [ ] **Step 2: Run** `cargo test --test api_push`. Expected: FAIL.
- [ ] **Step 3: Implement.** First check that the chosen crate builds (`cargo add sad-web-push` then `cargo build`). If it doesn't, use `web-push` with OpenSSL and add `libssl3` to the runtime image. Record the choice in the ledger.
- [ ] **Step 4: Run** `cargo test && cargo clippy --all-targets -- -D warnings`. Expected: clean.
- [ ] **Step 5: Commit** `"notifications: web push subscriptions and delivery"`

### Task 5: Yearly report, dashboard chart data, Excel sheets

**Files:** Modify `backend/src/domain/reports.rs`, `backend/src/domain/dashboard.rs`, `backend/src/api/reports.rs`, `backend/src/export/xlsx.rs`. Tests: `backend/tests/api_reports.rs`, `api_dashboard.rs`, `api_export.rs`.

**Interfaces:**
- `reports::yearly(pool, year: i32) -> AppResult<Yearly { year, months: Vec<MonthRow>, totals: MonthRow, perVehicle: Vec<VehicleRow> }>`, where `MonthRow { month: String /*"2026-01"*/, revenue, doCosts, maintenance, taxes, expenses, netProfit, orderCount }`. Each month calls `profit_loss` (no duplicated SQL). `perVehicle = per_vehicle(Jan 1 – Dec 31)`. `totals.month = "total"`.
- Route `GET /api/reports/yearly?year=` (default the current year; < 2000 or > 2100 → 422).
- Excel: `report=yearly&year=` → sheets `"Tahunan"` (12 rows + Total) and `"Per Truk Tahunan"`. Filename `Armada-tahunan-2026.xlsx`.
- Dashboard adds `prevMonthProfit: i64`, `trend: Vec<{month, revenue, netProfit}>` (6 months, oldest first, ending this month), `costBreakdown: {departure, handling /*loading+unloading*/, maintenance, taxes, expenses}`, and `vehicleProfit: Vec<{vehicleId, plate, profit}>` (top 5 by profit desc).

- [ ] **Step 1: Failing tests** using `seed_december`:
  - `yearly_december_matches_monthly`: `months[11].netProfit == -800000`, `months[10].revenue == 9000000` (DO4 in November), `totals.revenue == 18000000`, 12 months.
  - `yearly_bad_year_422`.
  - `dashboard_trend_and_breakdown`: today 2026-12-15 → `trend.len() == 6`, the last month is `"2026-12"` with `netProfit == -800000`, `prevMonthProfit == 9000000`, `costBreakdown.handling == 750000`, `vehicleProfit[0].plate == "B 1111 AA"`.
  - `export_yearly_sheets`: sheet names `["Tahunan","Per Truk Tahunan"]`, and the "Total" row revenue cell equals `18000000.0`.
- [ ] **Step 2: Run** the tests. Expected: FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run** `cargo test`. Expected: all pass.
- [ ] **Step 5: Commit** `"reports: yearly report, dashboard chart data, Excel yearly sheets"`

### Task 6: "Bersih" visual style and the notification bell

**Files:** Modify `frontend/src/styles/main.css` (tokens per Global Constraints, a `glass` utility, `card` = white + border `#E6EEED` + very soft shadow, `hero` = radial gradient `#1F8A86 → #0B4F4F → #073838` plus a decorative circle), `layouts/BottomNav.vue` (floating: `inset-x-3 bottom-3`, rounded-[22px], glass), `layouts/AppLayout.vue` (sticky glass top header on all widths holding the page-independent bell; desktop puts it at the top right). Create `features/notifications/{api.ts, NotificationBell.vue, NotificationPanel.vue}`, `shared/lib/relativeTime.ts`. Tests: `frontend/tests/notificationBell.test.ts`, `relativeTime.test.ts`.

**Interfaces:**
- `useNotifications()`: vue-query `['notifications']`, `refetchInterval: 60_000`, plus refetch on window focus. Mutations `markRead(id)` and `markAllRead()` invalidate it.
- `NotificationBell`: shows a badge with `unread` (9+ when > 9). Clicking opens `NotificationPanel` (a dropdown on desktop, a bottom sheet `Modal` on phones). Clicking an item calls `markRead` and then `router.push(item.url)`.
- `relativeTime(iso: string, now: Date): string` → `"baru saja"` (< 1 min), `"5 mnt lalu"`, `"3 jam lalu"`, `"kemarin"`, else `formatDate`.

- [ ] **Step 1: Failing tests**:
  - relativeTime cases: 30 s → "baru saja"; 5 min → "5 mnt lalu"; 3 h → "3 jam lalu"; 1 day → "kemarin"; 5 days → "21 Des 2026" (with now = 26 Des).
  - Bell (fetch stubbed): `unread: 12` shows "9+"; clicking the bell then an item POSTs `/api/notifications/5/read` and pushes `/orders/1` (mock router).
- [ ] **Step 2: Run** `cd frontend && npm test`. Expected: FAIL.
- [ ] **Step 3: Implement**, and restyle the existing pages only through tokens and the `card`/`hero` utilities. No page structure changes.
- [ ] **Step 4: Run** `npm test && npm run typecheck && npm run lint && npm run build`. Expected: pass. Then do a manual check at 390px and 1280px: the bottom nav floats with glass, the header sticks with glass, and the bell badge shows.
- [ ] **Step 5: Commit** `"frontend: clean style, floating glass nav, notification bell"`

### Task 7: Web Push in the browser

**Files:** Create `frontend/src/sw.ts` (precache via `workbox-precaching` `precacheAndRoute(self.__WB_MANIFEST)`, navigation fallback that excludes `/api`, a `push` handler that calls `showNotification(title, {body, tag, data:{url}, icon:'/icon-192.png', badge:'/icon-192.png'})`, and a `notificationclick` handler that focuses an open client and navigates to `url`, else `openWindow(url)`), `frontend/src/features/notifications/usePush.ts`, `features/settings/PushSection.vue`. Modify `vite.config.ts` (`strategies: 'injectManifest'`, `srcDir: 'src'`, `filename: 'sw.ts'`), and add `workbox-precaching`/`workbox-routing` as devDependencies. Test: `frontend/tests/usePush.test.ts`.

**Interfaces:**
- `urlBase64ToUint8Array(s: string): Uint8Array`
- `usePush()` → `{ supported: Ref<boolean>, needsInstall: Ref<boolean> /* iOS Safari, not standalone */, enabled: Ref<boolean>, enable(): Promise<void>, disable(): Promise<void>, error: Ref<string|null> }`. `enable` = `Notification.requestPermission()` → `registration.pushManager.subscribe({userVisibleOnly:true, applicationServerKey})` → POST `/api/push/subscriptions`. Denied → `error = "Izin notifikasi ditolak. Aktifkan lewat pengaturan browser."`. No public key → `supported = false`.
- `PushSection` in Settings: a status line plus an "Aktifkan notifikasi di perangkat ini" / "Matikan" button. On iOS-not-installed it explains "Tambahkan Armada ke Layar Utama dulu (Bagikan → Tambah ke Layar Utama)". The bell panel shows the same enable prompt when `supported && !enabled`.

- [ ] **Step 1: Failing tests**:
  - `urlBase64ToUint8Array('AQID')` → `[1,2,3]`.
  - `enable()` with stubbed `Notification.requestPermission → 'granted'`, a stubbed `navigator.serviceWorker.ready` whose `pushManager.subscribe` returns `{toJSON: () => ({endpoint:'https://p/1', keys:{p256dh:'x', auth:'y'}})}`, and fetch stubbed (`/api/push/key` → `{publicKey:'AQID'}`) → POST body equals `{endpoint:'https://p/1', keys:{p256dh:'x', auth:'y'}, userAgent: navigator.userAgent}` and `enabled` becomes true.
  - Permission `'denied'` → `error` equals the exact message and nothing is posted.
- [ ] **Step 2: Run** `npm test`. Expected: FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run** `npm test && npm run typecheck && npm run lint && npm run build` → pass, and `dist/sw.js` contains `"push"`. Manual: with VAPID keys from `scripts/vapid-keys.sh` in the backend env, enable push in Chrome on localhost, create a DO as another user, and a system notification appears. Clicking it opens the DO.
- [ ] **Step 5: Commit** `"frontend: web push opt-in and service worker"`

### Task 8: Dashboard charts and the yearly report tab

**Files:** Add `chart.js` + `vue-chartjs`. Create `frontend/src/shared/lib/charts.ts` (registration, teal palette, shared options: no gridline clutter, rupiah-short ticks, Indonesian month labels), `features/dashboard/{TrendChart.vue, CostDonut.vue, VehicleProfitBars.vue}`, `features/reports/YearlyReport.vue`. Modify `DashboardPage.vue` (hero shows the delta; charts below stats: trend full width, then donut + truck bars side by side on desktop and stacked on phones), `ReportsPage.vue` (tab "Tahunan" with a year picker ‹ 2026 ›, the Excel menu passes `report=yearly&year=`, print title "Laporan Tahunan {year}"), `shared/api/types.ts`. Test: `frontend/tests/charts.test.ts`.

**Interfaces:**
- `percentChange(cur: number, prev: number): number | null`: `null` when `prev <= 0`, else `Math.round((cur - prev) / prev * 100)`.
- `shortMonth("2026-12") → "Des"`.
- `trendChartData(trend)` → `{labels, datasets:[{label:'Pendapatan', backgroundColor:'#DCEFEC'}, {label:'Laba', backgroundColor:'#11696A'}]}`. Negative profit bars use `#C8423B`.
- `costChartData(b)` → 5 labels `['Modal berangkat','Jasa muat & bongkar','Maintenance','Pajak','Pengeluaran']`. Zero slices are dropped; when everything is zero, return `null` and the card shows "Belum ada biaya bulan ini".

- [ ] **Step 1: Failing tests** (Review Focus 5): `percentChange(110, 100) === 10`, `percentChange(50, 0) === null`, `percentChange(50, -20) === null`, `percentChange(-800000, 9000000) === -109`. `shortMonth('2026-01') === 'Jan'`. `trendChartData` colors a negative profit bar red. `costChartData` with all zeros → `null`.
- [ ] **Step 2: Run** `npm test`. Expected: FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run** `npm test && npm run typecheck && npm run lint && npm run build` → pass. Manual at 390px and 1280px: the charts render with real data, the hero delta shows, the Tahunan tab prints, and its Excel opens.
- [ ] **Step 5: Commit** `"frontend: dashboard charts and yearly report"`
