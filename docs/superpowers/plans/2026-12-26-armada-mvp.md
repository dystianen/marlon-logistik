# Armada MVP Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Build Armada, a bookkeeping web app for one trucking business: vehicles, maintenance, vehicle taxes, DOs, receipts (penerimaan), customer payments, monthly expenses, and reports you can print (PDF) and export to Excel.

**Architecture:** One Rust binary (axum) serves a REST API under `/api/*` on PostgreSQL 16, with migrations run on startup. Business rules (DO status, profit, receivables, reports) live in `backend/src/domain/*` and are tested through the HTTP API, the way cash-tracker does it. The Vue 3 SPA calls the API with a cookie session. In production, Caddy serves the SPA and proxies `/api` and `/healthz`. All of it runs under Podman compose on its own server.

**Tech Stack:** Rust (axum 0.8, sqlx 0.8 postgres, chrono, chrono-tz, rust_xlsxwriter, reqwest/rustls), PostgreSQL 16, Vue 3 + Vite + TypeScript, @tanstack/vue-query, pinia, vue-router, Tailwind v4, lucide-vue-next, vite-plugin-pwa, vitest, Caddy 2, Podman.

**Spec:** `PRD.md` (read it alongside this plan). Project context: `CLAUDE.md`. Pattern repo: `~/Dev/cash-tracker`. Copy patterns from it, but never its features (Telegram, groups, crypto, parser, i18n).

## Global Constraints

- Money is integer Rupiah everywhere: `BIGINT` in SQL, `i64` in Rust, `number` in TS. No floats. Qty is `NUMERIC(12,2)` with no decimal crate: JSON carries qty as a string (`"12.5"`). Validate it against `^\d{1,10}(\.\d{1,2})?$` and > 0, write it with `$n::numeric`, and read it back with `qty::text`.
- All UI text and API error messages are in Bahasa Indonesia. No i18n library.
- Timezone is fixed: `Asia/Jakarta`. "Today" = `(state.clock)()` converted to Asia/Jakarta.
- Every create/update/delete of business data writes one `audit_log` row in the same DB transaction.
- Reports are always computed from raw rows. Never store totals.
- Owner and admin have identical access. There are no roles.
- Photos are only reachable through authenticated `/api` routes. Max 10 MB, accepted types `image/jpeg`, `image/png`, `image/webp`.
- Online only: no offline storage or sync queue. The PWA is install-only.
- Color tokens (PRD 4.2): `primary-900 #0B4F4F`, `primary-700 #11696A`, `primary-100 #DCEFEC`, `bg #EEF5F4`, `surface #FFFFFF`, `text #14302F`, `muted #6B807E`.
- Breakpoints: phone `< 768px` gets the bottom nav; desktop `≥ 1024px` gets the sidebar.
- Error JSON shape: `{"error": "<code>", "message": "<Indonesian text>"}`. Codes: `not_found` 404, `unauthorized` 401, `validation` 422, `unsupported_media_type` 415, `payload_too_large` 413, `internal` 500.

## Review Focus

1. **Rupiah typed with dots on a phone** (`1.500.000`, `1500rb` is out of scope): it must save as `1500000`. If it saves as `1.5`, or input is rejected, profit is wrong. Test in Task 11 (`parseRupiah`).
2. **Editing a DO's price below what was already paid, or adding an overpayment**: reject with a clear message, so receivables never go negative. Tests in Task 6.
3. **Deleting a truck, customer or expense category that is still used**: answer 422 with "masih dipakai" instead of a 500 from the foreign key. Tests in Tasks 3, 4, 7.
4. **Uploading a HEIC or oversized photo from a phone**: the client converts to JPEG ≤ 1600px before upload, and the server rejects anything else with 415/413 and an Indonesian message. Tests in Task 5 (server) and Task 13 (client compression is called before upload).
5. **Excel export disagreeing with the screen**: both must come from the same report functions. Task 9's test compares Excel cell values to the JSON report for the same period.

---

## File Structure

```
armada/
  CLAUDE.md  PRD.md  README.md  compose.yaml  Caddyfile  .env.example
  scripts/dev-db.sh  scripts/backup.sh
  backend/
    Cargo.toml  Containerfile
    migrations/0001_core.sql … 0007_settings.sql
    src/
      main.rs            startup: config, pool, migrate, seed users, serve
      lib.rs             build_app(state) -> Router
      config.rs          Config::from_env, Config::for_tests
      state.rs           AppState
      error.rs           AppError, AppResult
      time.rs            today_jakarta(clock) -> NaiveDate
      google.rs          GoogleVerifier trait + Http + Fake (copied from cash-tracker)
      domain/
        mod.rs
        audit.rs         record(), list()
        users.rs  sessions.rs  settings.rs
        vehicles.rs  maintenances.rs  taxes.rs
        customers.rs  orders.rs  receipts.rs  photos.rs  payments.rs
        expenses.rs  reports.rs  dashboard.rs
      api/
        mod.rs           router()
        extract.rs       CurrentUser extractor, ApiJson, json_only middleware
        auth.rs  users.rs  settings.rs  audit.rs
        vehicles.rs  customers.rs  orders.rs  receipts.rs  payments.rs
        expenses.rs  reports.rs  dashboard.rs
      export/xlsx.rs     report workbook builder
    tests/
      common/mod.rs      TestApp
      api_auth.rs  api_vehicles.rs  api_orders.rs  api_receipts.rs
      api_payments.rs  api_expenses.rs  api_reports.rs  api_export.rs
      api_dashboard.rs  api_settings.rs
  frontend/
    package.json  vite.config.ts  index.html  Containerfile
    src/
      app/        main.ts App.vue router.ts
      layouts/    AppLayout.vue BottomNav.vue Sidebar.vue nav.ts
      shared/
        api/      client.ts queryClient.ts types.ts
        lib/      rupiah.ts date.ts status.ts compressImage.ts
        ui/       AppButton AppInput RupiahInput AppSelect Modal ConfirmDialog
                  Card StatCard StatusBadge EmptyState DataTable Toast
      features/
        auth/ dashboard/ vehicles/ orders/ customers/ expenses/ reports/ settings/
      styles/main.css   tokens + print CSS
    tests/          rupiah.test.ts date.test.ts status.test.ts compressImage.test.ts
```

---

### Task 1: Backend skeleton and test harness

**Files:**
- Create: `backend/Cargo.toml`, `backend/src/{main,lib,config,state,error,time,google}.rs`, `backend/src/domain/mod.rs`, `backend/src/api/{mod,extract}.rs`, `backend/migrations/0001_core.sql` (empty `SELECT 1;` placeholder for now), `backend/tests/common/mod.rs`, `backend/tests/api_health.rs`, `scripts/dev-db.sh`, `.env.example`, `.gitignore`
- Copy and adapt from cash-tracker: `google.rs` (verbatim), `api/extract.rs` (`cookie_value`, `json_only`, `ApiJson`; drop language and localization), `scripts/dev-db.sh`

**Interfaces:**
- Produces:
  - `Config { database_url: String, bind_addr: String, google_client_id: Option<String>, initial_user_emails: Vec<String>, cookie_secure: bool, dev_login: bool, upload_dir: PathBuf }`
  - `Config::from_env() -> anyhow::Result<Config>` and `Config::for_tests(upload_dir: PathBuf) -> Config` (dev_login true)
  - `AppState { pool: PgPool, config: Arc<Config>, google: Option<Arc<dyn GoogleVerifier>>, clock: Arc<dyn Fn() -> DateTime<Utc> + Send + Sync> }`
  - `AppError { NotFound, Unauthorized, Validation(String), UnsupportedMediaType, PayloadTooLarge, Internal(anyhow::Error) }`, `AppResult<T>`; `From<sqlx::Error>` maps `RowNotFound` → `NotFound` and foreign-key violation (SQLSTATE `23503`) → `Validation("Data masih dipakai oleh data lain")`
  - `time::today_jakarta(now: DateTime<Utc>) -> NaiveDate`
  - `build_app(state: AppState) -> Router` with `/healthz` → `"ok"` and `/api` nested
  - Test harness: `TestApp::new(pool) -> TestApp` (clock fixed at `2026-12-15T03:00:00Z`, fake Google verifier, temp upload dir), `app.request(method, path, body: Option<Value>, cookie: Option<&str>) -> (StatusCode, Value)`, `app.request_raw(method, path, content_type, bytes: Vec<u8>, cookie) -> (StatusCode, HeaderMap, Vec<u8>)`, `app.set_now(DateTime<Utc>)`
- `scripts/dev-db.sh`: container `armada-db`, user/db/password `armada`, host port **5433** (so it can run next to cash-tracker's 5432)

- [ ] **Step 1: Write the failing test** in `tests/api_health.rs`

```rust
#[sqlx::test(migrations = "./migrations")]
async fn healthz_ok(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let (status, _, body) = app.request_raw(Method::GET, "/healthz", "text/plain", vec![], None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body, b"ok");
}

#[sqlx::test(migrations = "./migrations")]
async fn unknown_api_route_is_404(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let (status, _) = app.request(Method::GET, "/api/nope", None, None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[test]
fn today_is_jakarta_date() {
    // 2026-12-15 18:30 UTC is already 16 Dec in Jakarta (UTC+7)
    let now = "2026-12-15T18:30:00Z".parse().unwrap();
    assert_eq!(armada::time::today_jakarta(now), NaiveDate::from_ymd_opt(2026, 12, 16).unwrap());
}
```

- [ ] **Step 2: Run** `./scripts/dev-db.sh && cd backend && DATABASE_URL=postgres://armada:armada@localhost:5433/armada cargo test --test api_health`. Expected: compile errors / FAIL.
- [ ] **Step 3: Implement the skeleton** with the interfaces above. The crate is named `armada`, with lib `armada` and bin `armada`. Dependencies are cash-tracker's minus `aes-gcm`, `hmac`, `base64`, `regex`, `async-trait` (keep it, since `google.rs` needs it), and use the same dev-deps plus `tempfile = "3"` and `futures = "0.3"`.
- [ ] **Step 4: Run** the same command. Expected: 3 passed.
- [ ] **Step 5: Commit** `git add backend scripts .env.example .gitignore && git commit -m "backend: skeleton, config, errors, test harness"`

---

### Task 2: Users, login, sessions, audit log

**Files:**
- Modify: `backend/migrations/0001_core.sql`
- Create: `backend/src/domain/{users,sessions,audit}.rs`, `backend/src/api/{auth,users}.rs`, `backend/tests/api_auth.rs`

**Schema (0001_core.sql):**
```sql
CREATE TABLE users (id BIGSERIAL PRIMARY KEY, email TEXT NOT NULL, name TEXT,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now());
CREATE UNIQUE INDEX users_email_uq ON users (lower(email));
CREATE TABLE sessions (token_hash TEXT PRIMARY KEY,
  user_id BIGINT NOT NULL REFERENCES users(id) ON DELETE CASCADE, expires_at TIMESTAMPTZ NOT NULL);
CREATE TABLE audit_log (id BIGSERIAL PRIMARY KEY, user_id BIGINT REFERENCES users(id) ON DELETE SET NULL,
  at TIMESTAMPTZ NOT NULL DEFAULT now(), entity TEXT NOT NULL, entity_id BIGINT NOT NULL,
  action TEXT NOT NULL CHECK (action IN ('create','update','delete')), before JSONB, after JSONB);
CREATE INDEX audit_entity_idx ON audit_log (entity, entity_id);
```

**Interfaces:**
- Produces:
  - `users::seed_initial(pool, emails: &[String]) -> AppResult<u64>`: inserts emails only when `users` is empty. Called from `main.rs`.
  - `users::find_by_email(pool, email) -> AppResult<Option<User>>`, `User { id: i64, email: String, name: Option<String> }`
  - `sessions::create(pool, user_id) -> AppResult<String>` (30-day expiry, cookie `armada_session`, HttpOnly, SameSite=Lax, Secure from config). `sessions::user_for_token`, `sessions::delete`: copy from cash-tracker.
  - `api::extract::CurrentUser(pub User)`: an axum extractor that returns `Unauthorized` without a valid session.
  - `audit::record(tx: &mut PgConnection, user_id: i64, entity: &str, entity_id: i64, action: &str, before: Option<Value>, after: Option<Value>) -> AppResult<()>`. Every later domain mutation calls it.
  - Routes: `GET /api/config` → `{googleClientId, devLogin}`; `POST /api/auth/google {credential}`; `POST /api/auth/dev-login {email}` (only when `dev_login`); `POST /api/auth/logout`; `GET /api/me` → `User`; `GET /api/users`; `POST /api/users {email}`; `DELETE /api/users/{id}`
- Rules: Google login succeeds only if the verified email matches an existing user (case-insensitive). Otherwise 401 with message `"Email ini belum terdaftar. Minta pemilik menambahkannya di Pengaturan."`. On first login, `name` is filled from Google. You cannot delete yourself (`"Tidak bisa menghapus akun sendiri"`), so the last user can never be deleted.
- TestApp helper: `app.login(email) -> String` (inserts the user if missing, calls dev-login, returns the cookie header value).

- [ ] **Step 1: Write failing tests** in `tests/api_auth.rs`:
  - `seed_only_when_empty`: `seed_initial(["a@x.id","b@x.id"])` → 2, then `seed_initial(["c@x.id"])` → 0
  - `google_login_registered_email_ok`: fake verifier returns `A@X.id`, user `a@x.id` exists → 200 and a `set-cookie` header containing `armada_session=`
  - `google_login_unknown_email_401`: message equals the exact text above
  - `me_requires_session`: `GET /api/me` without cookie → 401
  - `add_and_list_users`: `POST /api/users {"email":"b@x.id"}` → 201; `GET /api/users` length 2; adding `B@x.id` again → 422 `"Email sudah terdaftar"`
  - `cannot_delete_self`: 422 with the exact message
  - `user_create_is_audited`: after adding a user, `audit_log` has a row with `entity='user'`, `action='create'`, `after->>'email' = 'b@x.id'`
  - `logout_clears_session`: after logout, `GET /api/me` → 401
- [ ] **Step 2: Run** `cargo test --test api_auth`. Expected: FAIL.
- [ ] **Step 3: Implement** the schema, domain, and routes above.
- [ ] **Step 4: Run** `cargo test`. Expected: all pass.
- [ ] **Step 5: Commit** `git commit -am "auth: google login with allowlist, sessions, users, audit log"` (add the new files first)

---

### Task 3: Vehicles, maintenance, vehicle taxes

**Files:**
- Create: `backend/migrations/0002_vehicles.sql`, `backend/src/domain/{vehicles,maintenances,taxes}.rs`, `backend/src/api/vehicles.rs`, `backend/tests/api_vehicles.rs`

**Schema:** every data table from here on gets `created_at, updated_at TIMESTAMPTZ NOT NULL DEFAULT now(), created_by, updated_by BIGINT REFERENCES users(id)`.
```sql
vehicles(id, plate TEXT NOT NULL, kind TEXT, year SMALLINT, notes TEXT, active BOOLEAN NOT NULL DEFAULT true)
  UNIQUE INDEX on upper(replace(plate,' ',''))
maintenances(id, vehicle_id → vehicles RESTRICT, date DATE NOT NULL, description TEXT NOT NULL,
  cost BIGINT NOT NULL CHECK (cost >= 0), workshop TEXT, odometer INTEGER)
vehicle_taxes(id, vehicle_id → vehicles RESTRICT, kind TEXT NOT NULL CHECK (kind IN
  ('stnk_tahunan','stnk_5_tahunan','kir','lainnya')), due_date DATE NOT NULL, paid_date DATE,
  cost BIGINT NOT NULL DEFAULT 0 CHECK (cost >= 0))
```

**Interfaces:**
- Routes (all need `CurrentUser`, all audited with entity `vehicle` / `maintenance` / `vehicle_tax`):
  - `GET /api/vehicles?active=true|false` and `POST /api/vehicles`. `GET /api/vehicles/{id}`, `PATCH`, `DELETE`. `GET` returns the vehicle plus `maintenances[]` and `taxes[]`, newest first.
  - `POST /api/vehicles/{id}/maintenances`, `PATCH/DELETE /api/maintenances/{id}`
  - `POST /api/vehicles/{id}/taxes`, `PATCH/DELETE /api/taxes/{id}`, `POST /api/taxes/{id}/pay {paidDate, cost}` → `{tax, suggestedNext: {kind, dueDate}}`
  - `GET /api/taxes/due` → unpaid taxes with `due_date <= today + 30 days`, each with `daysLeft` (negative when overdue), sorted by `due_date`
- `taxes::next_due(kind: TaxKind, due: NaiveDate) -> NaiveDate`: `stnk_tahunan` → +1 year, `stnk_5_tahunan` → +5 years, `kir` → +6 months, `lainnya` → +1 year. Use `chrono::Months` so 29 Feb clamps to 28 Feb.
- JSON uses camelCase (`#[serde(rename_all = "camelCase")]`) everywhere.

- [ ] **Step 1: Write failing tests** in `tests/api_vehicles.rs`:
  - `create_and_get_vehicle`: POST `{"plate":"B 1234 XY","kind":"Fuso","year":2019}` → 201, then GET shows `active: true`
  - `duplicate_plate_ignores_spaces_and_case`: `"b1234xy"` after `"B 1234 XY"` → 422 `"Plat nomor sudah terdaftar"`
  - `maintenance_requires_description_and_nonnegative_cost`: cost `-1` → 422
  - `delete_vehicle_with_maintenance_is_422`: message `"Data masih dipakai oleh data lain"` (Review Focus 3)
  - `next_due_rules` (unit test): `(stnk_tahunan, 2026-03-10)` → `2027-03-10`; `(stnk_5_tahunan, 2026-03-10)` → `2031-03-10`; `(kir, 2026-08-31)` → `2027-02-28`; `(stnk_tahunan, 2028-02-29)` → `2029-02-28`
  - `taxes_due_within_30_days`: with today = 2026-12-15, taxes due 2026-12-10 (unpaid), 2027-01-14, 2027-01-15, and 2026-12-20 (paid) → the response has exactly the first two, with `daysLeft` `-5` and `30`
  - `pay_tax_returns_suggestion`: pay a `kir` due 2026-12-20 → `suggestedNext.dueDate == "2027-06-20"`
  - `vehicle_update_is_audited`: PATCH plate → an audit row with `before.plate` = old and `after.plate` = new
- [ ] **Step 2: Run** `cargo test --test api_vehicles`. Expected: FAIL.
- [ ] **Step 3: Implement** the migration, domain, and routes.
- [ ] **Step 4: Run** `cargo test`. Expected: all pass.
- [ ] **Step 5: Commit** `"vehicles: trucks, maintenance, taxes with due reminders"`

---

### Task 4: Customers and DOs

**Files:**
- Create: `backend/migrations/0003_orders.sql`, `backend/src/domain/{customers,orders}.rs`, `backend/src/api/{customers,orders}.rs`, `backend/tests/api_orders.rs`

**Schema:**
```sql
customers(id, name TEXT NOT NULL, phone TEXT, address TEXT)  UNIQUE INDEX lower(name)
delivery_orders(id, number TEXT NOT NULL UNIQUE, date DATE NOT NULL,
  vehicle_id → vehicles RESTRICT, customer_id → customers RESTRICT,
  origin TEXT, destination TEXT,
  price BIGINT NOT NULL CHECK (price >= 0), departure_cost BIGINT NOT NULL DEFAULT 0 CHECK (>= 0),
  loading_fee BIGINT NOT NULL DEFAULT 0 CHECK (>= 0),
  status TEXT NOT NULL DEFAULT 'dibuat' CHECK (status IN ('dibuat','berangkat','batal')),
  cancel_reason TEXT, notes TEXT)
do_items(id, do_id → delivery_orders ON DELETE CASCADE, name TEXT NOT NULL,
  qty NUMERIC(12,2) NOT NULL CHECK (qty > 0), unit TEXT NOT NULL, position SMALLINT NOT NULL)
```
Only `dibuat | berangkat | batal` are stored. `diterima` and `lunas` are derived (see below).

**Interfaces:**
- Produces:
  - `orders::derive_status(stored: &str, has_receipt: bool, paid: i64, price: i64) -> DoStatus`: `batal` if stored is batal; else if `has_receipt` then `lunas` if `paid >= price`, otherwise `diterima`; else the stored value. `DoStatus` serializes as lowercase.
  - `orders::payment_status(paid: i64, price: i64) -> PaymentStatus`: `belum` if paid = 0 (and price > 0), `sebagian` if 0 < paid < price, `lunas` if paid ≥ price.
  - `orders::next_number(conn, date: NaiveDate) -> AppResult<String>`: `DO-YYMM-NNN` (e.g. `DO-2612-007`), where NNN = 1 + the max numeric suffix among numbers with that prefix. Run inside the create transaction after `SELECT pg_advisory_xact_lock(hashtext('do_number'))`.
  - `OrderView` (JSON): `{id, number, date, vehicle:{id,plate}, customer:{id,name}, origin, destination, items:[{id,name,qty,unit}], price, departureCost, loadingFee, unloadingFee (0 if no receipt), profit, profitFinal (true when a receipt exists), paid, paymentStatus, status, cancelReason, notes, hasShortage}`. `profit = price − departureCost − loadingFee − unloadingFee`. For `batal`, `profit = −(departureCost + loadingFee)`.
  - Routes: `GET/POST /api/customers`, `PATCH/DELETE /api/customers/{id}`; `GET /api/orders?status=&vehicleId=&customerId=&from=&to=&q=&shortage=true` (q matches number or customer name); `POST /api/orders` (customer is `customerId` or `customerName`, which creates the customer if missing, case-insensitive); `GET/PATCH/DELETE /api/orders/{id}`; `POST /api/orders/{id}/depart`; `POST /api/orders/{id}/cancel {reason}`
  - Order PATCH replaces `items` wholesale when the field is present.
- Rules (from PRD 3.5):
  - `depart` only from `dibuat`.
  - `cancel` needs a non-empty reason, no receipt, and no payments. The message lists what blocks it: `"DO tidak bisa dibatalkan: sudah ada penerimaan"` / `"… sudah ada pembayaran"`.
  - A cancelled DO cannot be edited, departed, or given a receipt.
  - At least 1 item is required.
  - Vehicles that are not active are rejected on create (`"Truk tidak aktif"`).
  - A manual `number` that already exists → 422 `"Nomor DO sudah dipakai"`.
  - Deleting a DO cascades its items, receipt, photos, and payments, after the frontend confirms. The audit row stores the full `OrderView` in `before`.

- [ ] **Step 1: Write failing tests** in `tests/api_orders.rs`:
  - `derive_status_table` (unit): `("dibuat",false,0,100)→dibuat`, `("berangkat",true,50,100)→diterima`, `("berangkat",true,100,100)→lunas`, `("batal",false,0,100)→batal`, `("berangkat",false,100,100)→berangkat`
  - `numbers_are_sequential_per_month`: two DOs dated 2026-12-03 → `DO-2612-001`, `DO-2612-002`; one dated 2027-01-02 → `DO-2701-001`
  - `concurrent_creates_get_unique_numbers` (Review Focus): 10 creates via `futures::future::join_all` → 10 distinct numbers
  - `manual_duplicate_number_422`
  - `create_with_new_customer_name_creates_customer`: then `GET /api/customers` contains it, and a second DO with `"pt maju jaya"` reuses the same id
  - `profit_before_receipt_is_provisional`: price 5_000_000, departure 2_000_000, loading 300_000 → `profit 2_700_000`, `profitFinal false`
  - `depart_then_cancel_rules`: depart twice → 422 on the second; cancel without a reason → 422; cancel with a reason → status `batal`, and `profit == -2_300_000`
  - `inactive_vehicle_rejected`, `zero_items_rejected`
  - `delete_customer_with_orders_422` (Review Focus 3)
- [ ] **Step 2: Run** `cargo test --test api_orders`. Expected: FAIL.
- [ ] **Step 3: Implement** the migration, domain, and routes. Load `OrderView` with one query (LEFT JOIN receipt and a payments sum) plus one items query.
- [ ] **Step 4: Run** `cargo test`. Expected: all pass.
- [ ] **Step 5: Commit** `"orders: customers, DO with numbering, status rules, profit"`

---

### Task 5: Receipts (penerimaan) and delivery-note photos

**Files:**
- Create: `backend/migrations/0004_receipts.sql`, `backend/src/domain/{receipts,photos}.rs`, `backend/src/api/receipts.rs`, `backend/tests/api_receipts.rs`

**Schema:**
```sql
receipts(id, do_id → delivery_orders ON DELETE CASCADE UNIQUE, date DATE NOT NULL,
  receiver_name TEXT NOT NULL, unloading_fee BIGINT NOT NULL DEFAULT 0 CHECK (>= 0),
  delivery_note_number TEXT, notes TEXT)
receipt_items(id, receipt_id → receipts ON DELETE CASCADE, do_item_id → do_items ON DELETE CASCADE,
  qty_received NUMERIC(12,2) NOT NULL CHECK (qty_received >= 0), UNIQUE(receipt_id, do_item_id))
receipt_photos(id, receipt_id → receipts ON DELETE CASCADE, file_name TEXT NOT NULL,
  content_type TEXT NOT NULL, size INTEGER NOT NULL)
```

**Interfaces:**
- Routes:
  - `PUT /api/orders/{id}/receipt {date, receiverName, unloadingFee, deliveryNoteNumber, notes, items:[{doItemId, qtyReceived}]}` creates or replaces the receipt. Items that are left out default to the DO qty. If the DO is still `dibuat`, it is set to `berangkat`. Rejected when the DO is `batal`.
  - `GET /api/orders/{id}/receipt` → `{…, items:[{doItemId, name, unit, qtySent, qtyReceived, shortage}], photos:[{id, url:"/api/photos/{id}"}]}`
  - `DELETE /api/orders/{id}/receipt`: the DO falls back to `berangkat` (stored status is unchanged; the status is derived) and its photo files are deleted from disk.
  - `POST /api/orders/{id}/receipt/photos`: the raw body is the image. `Content-Type` must be one of the 3 allowed types, or 415 `"Format foto harus JPEG, PNG, atau WebP"`. Over 10 MB → 413 `"Ukuran foto maksimal 10 MB"`. Register this route **outside** the `json_only` route_layer, with `DefaultBodyLimit::max(10 * 1024 * 1024)`.
  - `GET /api/photos/{id}` streams the file (auth required) with `Cache-Control: private, max-age=86400`. `DELETE /api/photos/{id}`.
- Files are written as `{upload_dir}/receipts/{receipt_id}/{random_token}.{ext}`. The DB row is inserted in the same request. If the DB insert fails, the file is removed.
- `OrderView.hasShortage` = any `qty_received < qty`.

- [ ] **Step 1: Write failing tests** in `tests/api_receipts.rs`:
  - `put_receipt_marks_diterima_and_finalizes_profit`: DO price 5_000_000, departure 2_000_000, loading 300_000; receipt with unloadingFee 250_000 → the order has `status "diterima"`, `profit 2_450_000`, `profitFinal true`
  - `missing_items_default_to_sent_qty` and `shortage_flagged`: send 98 of 100 → `shortage "2.00"` and the order's `hasShortage true`; `GET /api/orders?shortage=true` returns only that DO
  - `receipt_on_dibuat_sets_berangkat`
  - `receipt_on_batal_422`
  - `delete_receipt_returns_to_berangkat_and_removes_files`: upload a photo, delete the receipt → status `berangkat` and the file no longer exists on disk
  - `photo_upload_roundtrip`: POST 3 bytes as `image/jpeg` → 201 with `{id}`; GET `/api/photos/{id}` → the same bytes with content-type `image/jpeg`
  - `photo_requires_login`: GET without cookie → 401
  - `photo_heic_415`, `photo_over_10mb_413` (Review Focus 4)
- [ ] **Step 2: Run** `cargo test --test api_receipts`. Expected: FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run** `cargo test`. Expected: all pass.
- [ ] **Step 5: Commit** `"receipts: penerimaan per DO with qty check and delivery-note photos"`

---

### Task 6: Customer payments and receivables

**Files:**
- Create: `backend/migrations/0005_payments.sql`, `backend/src/domain/payments.rs`, `backend/src/api/payments.rs`, `backend/tests/api_payments.rs`
- Modify: `backend/src/domain/orders.rs` (the price-edit guard)

**Schema:**
```sql
payments(id, do_id → delivery_orders ON DELETE CASCADE, date DATE NOT NULL,
  amount BIGINT NOT NULL CHECK (amount > 0), method TEXT NOT NULL CHECK (method IN ('transfer','tunai','lainnya')), notes TEXT)
```

**Interfaces:**
- Routes:
  - `GET/POST /api/orders/{id}/payments`, `PATCH/DELETE /api/payments/{id}`
  - `GET /api/receivables` → `{total, customers:[{customerId, name, total, orders:[{orderId, number, receiptDate, price, paid, outstanding, ageDays}]}]}`. Customers are sorted by total, highest first.
- Rules:
  - Payment on a `batal` DO → 422.
  - The sum of payments may never exceed the price. Message: `"Pembayaran melebihi sisa tagihan (sisa Rp 1.200.000)"`. Format with dots via `format_rupiah` (copy from cash-tracker `util.rs`).
  - Order PATCH with `price < paid` → 422 `"Harga tidak boleh lebih kecil dari yang sudah dibayar (Rp …)"`.
  - Receivable = a DO with a receipt, not `batal`, and `paid < price`. `ageDays = today − receipt.date`.
  - Payments on DOs without a receipt are excluded from receivables. They show on the order as `paid` (the "uang muka" label is a frontend concern).

- [ ] **Step 1: Write failing tests**:
  - `partial_then_full_payment_status`: price 5_000_000; pay 2_000_000 → `paymentStatus "sebagian"` and status `diterima` (receipt exists); pay 3_000_000 → `lunas` / `lunas`
  - `overpayment_rejected_with_remaining` (Review Focus 2): after 4_000_000 is paid, paying 1_500_000 → 422, and the message contains `"Rp 1.000.000"`
  - `price_below_paid_rejected` (Review Focus 2)
  - `receivables_only_received_unpaid`: 3 DOs (received + partly paid, received + fully paid, not received + paid 1_000_000) → only the first, `outstanding` correct, `ageDays` = 5 when receipt date = 2026-12-10 and today = 2026-12-15
  - `payment_on_batal_422`
- [ ] **Step 2: Run** `cargo test --test api_payments`. Expected: FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run** `cargo test`. Expected: all pass.
- [ ] **Step 5: Commit** `"payments: customer payments, overpayment guard, receivables"`

---

### Task 7: Monthly expenses and categories

**Files:**
- Create: `backend/migrations/0006_expenses.sql`, `backend/src/domain/expenses.rs`, `backend/src/api/expenses.rs`, `backend/tests/api_expenses.rs`

**Schema:**
```sql
expense_categories(id, name TEXT NOT NULL) UNIQUE INDEX lower(name)
  seeded in the migration: 'Gaji','Sewa','Listrik & Air','Telepon & Internet','Lainnya'
expenses(id, date DATE NOT NULL, category_id → expense_categories RESTRICT,
  amount BIGINT NOT NULL CHECK (amount > 0), description TEXT, vehicle_id → vehicles RESTRICT NULL)
```

**Interfaces:**
- Routes: `GET/POST /api/expense-categories`, `PATCH/DELETE /api/expense-categories/{id}`; `GET /api/expenses?from=&to=&categoryId=&vehicleId=`, `POST`, `PATCH/DELETE /api/expenses/{id}`. The list returns `{items, total}`.

- [ ] **Step 1: Write failing tests**: `default_categories_seeded` (5 names, in order), `create_and_filter_by_month`, `delete_used_category_422` (Review Focus 3), `duplicate_category_name_422`, `expense_with_vehicle_is_listed_on_vehicle_filter`.
- [ ] **Step 2: Run** `cargo test --test api_expenses`. Expected: FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run** `cargo test`. Expected: all pass.
- [ ] **Step 5: Commit** `"expenses: monthly expenses with editable categories"`

---

### Task 8: Reports (JSON)

**Files:**
- Create: `backend/src/domain/reports.rs`, `backend/src/api/reports.rs`, `backend/tests/api_reports.rs`

**Interfaces:**
- Produces (used by Task 9 and the frontend):
  - `Period { from: NaiveDate, to: NaiveDate }` (inclusive). Parsed from the query: `?month=2026-12` or `?from=&to=`. The default is the current Jakarta month. `from > to`, or a range over 366 days → 422.
  - `reports::profit_loss(pool, &Period) -> ProfitLoss { revenue, doCosts: {departure, loading, unloading, total}, grossProfit, maintenance, taxes, expenses, netProfit, orderCount (non-batal DOs in the period), provisionalCount }`
  - `reports::per_vehicle(pool, &Period) -> Vec<VehicleRow { vehicleId, plate, orderCount, revenue, doCosts, maintenance, taxes, expenses, profit }>`, including vehicles that only have costs
  - `reports::orders(pool, &Period) -> Vec<OrderView>` (reuses `orders::list`)
  - `reports::receivables(pool) -> Receivables` (reuses Task 6)
  - `reports::spending(pool, &Period) -> Spending { maintenance:{total, items}, taxes:{total, items}, expenses:{total, byCategory:[{name,total,items}]} }`
  - Routes: `GET /api/reports/profit-loss|vehicles|orders|receivables|spending?…`
- Rules (PRD 3.9a):
  - Revenue = `price` of non-batal DOs with `date` in the period.
  - DO costs = departure + loading for **all** DOs in the period (batal included), plus unloading from receipts of non-batal DOs in the period (by **DO date**).
  - Maintenance by `maintenances.date`. Taxes by `paid_date` (unpaid excluded). Expenses by `expenses.date`.
  - `grossProfit = revenue − doCosts.total`. `netProfit = grossProfit − maintenance − taxes − expenses`.
  - `provisionalCount` = non-batal DOs in the period without a receipt.
  - Per vehicle: the same rules grouped by `vehicle_id`. Expenses only count when `vehicle_id` is set.

- [ ] **Step 1: Write failing tests** with one fixture builder `seed_december(app: &TestApp, cookie: &str)` in `tests/common/mod.rs` (reused by Tasks 9 and 10) that creates:
  - Truck A with DO1 (2026-12-03, price 5_000_000, dep 2_000_000, load 300_000, receipt unload 250_000)
  - Truck A with DO2 (2026-12-20, price 4_000_000, dep 1_500_000, load 200_000, departed, no receipt)
  - Truck B with DO3 (2026-12-05, batal, dep 500_000, load 0)
  - Truck A with DO4 (2026-11-28, price 9_000_000)
  - maintenance on A 2026-12-10 for 750_000
  - a tax on B paid 2026-12-12 for 1_200_000, and an unpaid tax on A
  - expense Gaji 2026-12-31 for 3_000_000, and expense Lainnya 2026-12-15 for 100_000 tied to B

  Tests:
  - `profit_loss_december`: revenue 9_000_000; doCosts {departure 4_000_000, loading 500_000, unloading 250_000, total 4_750_000}; grossProfit 4_250_000; maintenance 750_000; taxes 1_200_000; expenses 3_100_000; netProfit −800_000; orderCount 2 (non-batal); provisionalCount 1
  - `per_vehicle_december`: A profit 9_000_000 − 4_250_000 − 750_000 = 4_000_000; B profit −500_000 − 1_200_000 − 100_000 = −1_800_000
  - `period_boundaries_inclusive`: `?from=2026-12-31&to=2026-12-31` → expenses 3_000_000
  - `bad_period_422`: `?month=2026-13`, and `from > to`
  - `vehicles_reconcile_with_net`: sum of per-vehicle profits (2_200_000) − expenses without a vehicle (3_000_000) == netProfit (−800_000) (consistency anti-goal)
- [ ] **Step 2: Run** `cargo test --test api_reports`. Expected: FAIL.
- [ ] **Step 3: Implement** each report as one or two SQL aggregates. No per-row Rust loops over unbounded data.
- [ ] **Step 4: Run** `cargo test`. Expected: all pass.
- [ ] **Step 5: Commit** `"reports: profit-loss, per vehicle, orders, receivables, spending"`

---

### Task 9: Excel export

**Files:**
- Create: `backend/src/export/{mod,xlsx}.rs`, `backend/tests/api_export.rs`

**Interfaces:**
- `export::xlsx::workbook(reports: &[ReportSheet], settings: &BusinessSettings, period: &Period) -> AppResult<Vec<u8>>`. Each sheet starts with the business name, report title, and period, then a header row and data rows, then a bold **Total** row where relevant. Money cells use the numeric format `#,##0` (never text). Dates are Excel dates (`dd/mm/yyyy`).
- Route: `GET /api/reports/export.xlsx?report=profit-loss|vehicles|orders|receivables|spending|all&month=…`. `all` produces 5 sheets named `Laba Rugi`, `Per Truk`, `Daftar DO`, `Piutang`, `Pengeluaran`. Filename header: `Armada-<report>-<YYYY-MM or from_to>.xlsx`.
- Data comes only from the Task 8 functions.
- Depends on `settings` from Task 10. If Task 10 is not done yet, pass a default `BusinessSettings { name: "Armada", .. }`, and Task 10 wires the real one.

- [ ] **Step 1: Write failing tests** (read the bytes with `calamine`, as cash-tracker `tests/api_export.rs` does):
  - `export_all_has_five_named_sheets`
  - `excel_matches_json` (Review Focus 5): with `seed_december`, the `Laba Rugi` cell for "Laba bersih" equals `-800000.0` as a number, and every `Per Truk` profit cell equals the JSON `per_vehicle` profit
  - `money_cells_are_numbers`: the `Daftar DO` price column is `Data::Float`, not `Data::String`
  - `export_requires_login`: 401
- [ ] **Step 2: Run** `cargo test --test api_export`. Expected: FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run** `cargo test`. Expected: all pass.
- [ ] **Step 5: Commit** `"export: Excel workbook for all reports"`

---

### Task 10: Settings, audit history, dashboard

**Files:**
- Create: `backend/migrations/0007_settings.sql`, `backend/src/domain/{settings,dashboard}.rs`, `backend/src/api/{settings,audit,dashboard}.rs`, `backend/tests/{api_settings,api_dashboard}.rs`

**Schema:** `settings(id SMALLINT PRIMARY KEY CHECK (id = 1), business_name TEXT NOT NULL DEFAULT 'Armada', address TEXT, phone TEXT)`, with the single row inserted in the migration.

**Interfaces:**
- `GET/PUT /api/settings` → `BusinessSettings { businessName, address, phone }`. Audited.
- `GET /api/audit?entity=&entityId=&userId=&before=<id>&limit=50` → `[{id, at, user:{id,email,name}, entity, entityId, action, before, after}]`, newest first, with keyset paging on `id`.
- `GET /api/dashboard` → `{monthProfit (netProfit of the current month), monthRevenue, ordersOnRoad (count of status berangkat without a receipt), receivablesTotal, receivablesCount, taxesDue (from Task 3, max 5), recentOrders (last 5 by created_at)}`
- Wire the real settings into Task 9's export.

- [ ] **Step 1: Write failing tests**: `settings_default_and_update`, `audit_paging_and_filter` (create 3 vehicles, `limit=2` → 2 rows, `before=` the last id → 1 row; filter `entity=vehicle&entityId=` → that vehicle's rows only), `dashboard_numbers` (using `seed_december` with today 2026-12-15: `monthProfit −800_000`, `ordersOnRoad 1` (DO2), `taxesDue` contains the unpaid tax), `export_uses_business_name`.
- [ ] **Step 2: Run** the tests. Expected: FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run** `cargo test && cargo clippy -- -D warnings && cargo fmt --check`. Expected: clean.
- [ ] **Step 5: Commit** `"settings, audit history, dashboard summary"`

---

### Task 11: Frontend skeleton, design tokens, login, responsive shell

**Files:**
- Create: `frontend/*` per the File Structure. Copy and adapt from cash-tracker: `package.json` (drop vue-i18n, chart.js, and fonts other than one sans), `vite.config.ts` (drop the i18n plugin; manifest name `Armada`, `theme_color #0B4F4F`, `background_color #EEF5F4`, start_url `/`, proxy `/api` → `http://localhost:8080`), `shared/api/client.ts` (drop locale; messages from the server), `shared/lib/useRupiahInput.ts`, and `shared/ui/{Modal,ConfirmDialog,Toast}`
- Create: `src/styles/main.css` (Tailwind v4 `@theme` with the Global Constraints tokens, radius `--radius-card: 18px`, soft card shadow, and an `@media print` base that hides `nav`, `aside`, and `.no-print`), `src/shared/lib/{rupiah,date,status}.ts`, `src/features/auth/{LoginPage.vue,store.ts}`, `src/layouts/*`, `src/app/router.ts`
- Test: `frontend/tests/{rupiah,date,status}.test.ts`

**Interfaces:**
- `formatRupiah(n: number): string` → `"Rp 1.500.000"`, negative → `"−Rp 800.000"`
- `parseRupiah(s: string): number | null` → strips everything except digits and a leading minus
- `formatDate(iso: string): string` → `"26 Des 2026"`; `monthParam(d: Date): string` → `"2026-12"`
- `statusLabel(s: DoStatus)` → `Dibuat | Berangkat | Diterima | Lunas | Batal`; `statusTone(s)` → `neutral | info | primary | success | danger`
- `shared/api/types.ts`: TS types mirroring every backend JSON shape from Tasks 2–10 (`OrderView`, `ReceiptView`, `ProfitLoss`, …)
- Router: `/login` (public). Everything else needs a session via `GET /api/me` in a guard (401 → `/login`). Routes: `/`, `/orders`, `/orders/new`, `/orders/:id`, `/orders/:id/receipt`, `/vehicles`, `/vehicles/:id`, `/customers`, `/expenses`, `/receivables`, `/reports`, `/settings`, `/more`
- Layout:
  - Under 768px: `BottomNav` with Beranda, DO, Kendaraan, Laporan, Lainnya (→ `/more`, which lists Customer, Pengeluaran, Piutang, Pengaturan, Keluar).
  - At 1024px and up: `Sidebar` with all items.
  - In between: the bottom nav.
- Login page: the Google Identity Services button (as cash-tracker `features/auth`), a dev-login email field when `/api/config.devLogin`, and the 401 message shown as-is.

- [ ] **Step 1: Write failing tests**: `parseRupiah("1.500.000") === 1500000`, `parseRupiah("Rp 2.000") === 2000`, `parseRupiah("") === null`, `parseRupiah("abc") === null`, `formatRupiah(-800000) === "−Rp 800.000"`, `formatDate("2026-12-26") === "26 Des 2026"`, `statusLabel("lunas") === "Lunas"` (Review Focus 1)
- [ ] **Step 2: Run** `cd frontend && npm install && npm test`. Expected: FAIL.
- [ ] **Step 3: Implement** the libs, styles, layouts, router, and login.
- [ ] **Step 4: Run** `npm test && npm run typecheck && npm run build`. Expected: pass. Then manually, with the backend running (`DEV_LOGIN=true`, `INITIAL_USER_EMAILS=dev@armada.local`): log in at 390px and 1280px widths and see the bottom nav and the sidebar respectively.
- [ ] **Step 5: Commit** `"frontend: shell, tokens, login, responsive nav"`

---

### Task 12: Frontend — vehicles, maintenance, taxes

**Files:**
- Create: `frontend/src/features/vehicles/{api.ts, VehiclesPage.vue, VehicleDetailPage.vue, VehicleForm.vue, MaintenanceForm.vue, TaxForm.vue, PayTaxDialog.vue}`, `frontend/src/shared/ui/{RupiahInput.vue, DataTable.vue, StatusBadge.vue, StatCard.vue, Card.vue, EmptyState.vue}`

**Interfaces:**
- Consumes the Task 3 routes. `api.ts` exposes vue-query hooks: `useVehicles(active)`, `useVehicle(id)`, `useSaveVehicle()`, `useSaveMaintenance()`, `useSaveTax()`, `usePayTax()`, `useDeleteX()`. Each mutation invalidates `['vehicles']` and `['dashboard']`.
- `DataTable` props: `{columns: {key,label,align?,format?}[], rows, rowKey, mobileCard: slot}`. On desktop it renders a table. Under 768px it renders the `mobileCard` slot per row (a card list).
- Detail page: a header card in teal `primary-900` (plate, kind, year, this month's truck profit from `/api/reports/vehicles?month=`), plus tabs Maintenance | Pajak | DO.
- After paying a tax, `PayTaxDialog` shows `suggestedNext` with the button "Buat pajak berikutnya (jatuh tempo …)".
- The forms open as a bottom sheet (`Modal` full-width at the bottom) on phones and a centered modal on desktop. The save button is sticky at the bottom.
- An API 422 message shows under the form, as-is.

- [ ] **Step 1: Write a failing test** `tests/rupiahInput.test.ts` (with `@vue/test-utils`): typing `1500000` into `RupiahInput` displays `1.500.000` and emits `1500000`.
- [ ] **Step 2: Run** `npm test`. Expected: FAIL.
- [ ] **Step 3: Implement** the components and pages.
- [ ] **Step 4: Run** `npm test && npm run typecheck`. Expected: pass. Manual check at 390px: add a truck, add maintenance with `750.000`, add a tax due in 10 days and see it on the detail page, then pay it and accept the next-period suggestion.
- [ ] **Step 5: Commit** `"frontend: vehicles, maintenance, taxes"`

---

### Task 13: Frontend — DOs, receipts, payments, customers

**Files:**
- Create: `frontend/src/features/orders/{api.ts, OrdersPage.vue, OrderFormPage.vue, OrderDetailPage.vue, ItemsEditor.vue, ReceiptFormPage.vue, PhotoPicker.vue, PaymentDialog.vue}`, `frontend/src/features/customers/{api.ts, CustomersPage.vue, CustomerPicker.vue}`, `frontend/src/shared/lib/compressImage.ts`
- Test: `frontend/tests/compressImage.test.ts`, `frontend/tests/photoPicker.test.ts`

**Interfaces:**
- `compressImage(file: File, maxSide = 1600, quality = 0.82): Promise<Blob>`: decode with `createImageBitmap`, draw onto a canvas scaled so the longest side is ≤ maxSide, and export `image/jpeg`. If decoding fails, throw `Error("Foto tidak bisa dibaca. Coba ambil ulang dengan kamera.")`.
- `PhotoPicker` uses `<input type="file" accept="image/*" capture="environment" multiple>`. Each file goes through `compressImage`, then `POST /api/orders/{id}/receipt/photos` with `Content-Type: image/jpeg`. It shows thumbnails from `/api/photos/{id}` with a delete button.
- `CustomerPicker`: a combobox that searches existing customers. Typing a new name offers "Tambah «nama»", which sends `customerName`.
- `OrderFormPage` fields follow PRD 3.5 in order. The number is prefilled as "otomatis" and editable. `ItemsEditor` rows (name, qty, unit) have add and remove. A live "Perkiraan laba" card shows price − departure − loading.
- `OrderDetailPage`:
  - A status stepper `Dibuat → Berangkat → Diterima → Lunas` (or a red Batal banner with the reason).
  - A profit breakdown card, marked "sementara" when `!profitFinal`.
  - The item list with sent/received qty and shortage highlighted.
  - Receipt summary and photos.
  - Payments list with remaining balance. Payments before a receipt are labelled "Uang muka".
  - Actions by status: Berangkat, Catat Penerimaan, + Pembayaran, Batalkan, Edit, Hapus (ConfirmDialog).
- `OrdersPage`: status filter chips (Semua, Dibuat, Berangkat, Diterima, Lunas, Batal, Ada selisih), a search box, and a month filter. Cards on phones and a table on desktop.
- Dashboard quick action "Catat Penerimaan" opens a picker of DOs with status `berangkat`, then routes to `/orders/:id/receipt`.

- [ ] **Step 1: Write failing tests**:
  - `compressImage`: with a stubbed `createImageBitmap` returning a 4000×3000 bitmap and a stubbed canvas, it calls `drawImage` with 1600×1200 and `toBlob(…, 'image/jpeg', 0.82)`. When `createImageBitmap` rejects, it throws the exact Indonesian message.
  - `photoPicker` (Review Focus 4): selecting a `image/heic` file calls `compressImage` before the upload, and the upload request uses `Content-Type: image/jpeg`.
- [ ] **Step 2: Run** `npm test`. Expected: FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run** `npm test && npm run typecheck`. Expected: pass. Manual check at 390px: create a DO with a new customer and 2 items, mark it Berangkat, record a receipt with 98/100 and a photo taken from the file picker, add a partial payment and then the rest. The stepper should end at Lunas, and the profit should match a hand calculation.
- [ ] **Step 5: Commit** `"frontend: DO, penerimaan with photos, payments, customers"`

---

### Task 14: Frontend — dashboard, expenses, receivables, settings, history

**Files:**
- Create: `frontend/src/features/dashboard/DashboardPage.vue`, `frontend/src/features/expenses/{api.ts, ExpensesPage.vue, ExpenseForm.vue}`, `frontend/src/features/receivables/ReceivablesPage.vue`, `frontend/src/features/settings/{SettingsPage.vue, UsersSection.vue, CategoriesSection.vue, BusinessSection.vue, HistoryPage.vue}`, `frontend/src/layouts/MorePage.vue`

**Interfaces:**
- Dashboard (consumes `/api/dashboard`) follows the agreed sketch:
  - A greeting line ("Selamat pagi/siang/sore/malam, {name}").
  - A teal hero card "Laba {Bulan}" with an arrow button to `/reports`.
  - 3 stat cards: DO jalan, Belum lunas (with total), Pajak dekat.
  - Quick actions: + DO, Catat Penerimaan, + Biaya (a sheet: Maintenance / Pajak / Pengeluaran), + Pembayaran (a DO picker with outstanding balance).
  - Recent DOs.
  - On desktop the same content sits in a 12-column grid.
- `ExpenseForm`: date, category, amount (RupiahInput), description, optional truck.
- History: an infinite list using the `before` cursor, with filter by entity. Each row shows "who · when · action entity". Expanding a row shows the changed fields (before → after) only.
- Settings: business info, users (add email, delete with confirm; your own row has no delete button), and categories (add, rename, delete; the 422 message is shown).

- [ ] **Step 1: Write a failing test** `tests/history.test.ts` for `changedFields(before, after): {key, before, after}[]`, which returns only keys whose values differ, covering created (`before` null) and deleted (`after` null). Put it in `shared/lib/diff.ts`.
- [ ] **Step 2: Run** `npm test`. Expected: FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run** `npm test && npm run typecheck`. Expected: pass. Manual check: the dashboard numbers equal the backend `seed`-like data you entered in Task 13, and adding a user from Settings lets that email log in through dev-login.
- [ ] **Step 5: Commit** `"frontend: dashboard, expenses, receivables, settings, history"`

---

### Task 15: Frontend — reports, print/PDF, Excel download

**Files:**
- Create: `frontend/src/features/reports/{api.ts, ReportsPage.vue, ProfitLossReport.vue, VehiclesReport.vue, OrdersReport.vue, ReceivablesReport.vue, SpendingReport.vue, PrintHeader.vue, PeriodPicker.vue}`
- Modify: `frontend/src/styles/main.css` (print rules)

**Interfaces:**
- `ReportsPage` has tabs (Laba Rugi, Per Truk, Daftar DO, Piutang, Pengeluaran), a `PeriodPicker` (month selector and a custom range), and two buttons:
  - **Print / PDF** calls `window.print()`.
  - **Excel** opens a menu "Laporan ini" / "Semua laporan", which downloads `/api/reports/export.xlsx?report=…&month=…` via an `<a download>`.
- Print layout:
  - `@page { size: A4; margin: 14mm }`. Hide the nav, sidebar, buttons, and tabs.
  - `PrintHeader` (business name, address, phone from `/api/settings`, report title, period, print date) is visible only in print.
  - Tables use full width with `thead` repeated on page breaks and `break-inside: avoid` on rows.
  - Use black text on white (no teal backgrounds) so it prints cleanly.
- Profit-loss on screen follows the PRD 3.9a layout as a statement with a hint "{provisionalCount} DO labanya masih sementara".

- [ ] **Step 1: Write a failing test** `tests/period.test.ts` for `periodQuery(p: {month?: string, from?: string, to?: string}): string` in `shared/lib/date.ts`: `{month:"2026-12"}` → `"month=2026-12"`; `{from:"2026-12-01",to:"2026-12-15"}` → `"from=2026-12-01&to=2026-12-15"`.
- [ ] **Step 2: Run** `npm test`. Expected: FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run** `npm test && npm run typecheck && npm run build`. Expected: pass. Manual check: the print preview of Laba Rugi fits A4 with the header and no nav. The downloaded Excel opens, and its totals equal the screen.
- [ ] **Step 5: Commit** `"frontend: reports with print/PDF and Excel export"`

---

### Task 16: Deployment, backup, README

**Files:**
- Create: `compose.yaml`, `Caddyfile`, `backend/Containerfile`, `frontend/Containerfile`, `scripts/backup.sh`, `README.md`
- Copy and adapt from cash-tracker: the same container files (binary name `armada`) and a Caddyfile without `/telegram`.

**Interfaces:**
- `compose.yaml` services:
  - `db` (postgres:16, volume `pgdata`)
  - `backend` (env_file `.env`, `UPLOAD_DIR=/data/uploads`, volume `uploads:/data/uploads`, `COOKIE_SECURE=true`, `DEV_LOGIN=false`, runs as uid 10001; the volume must be writable by it, so the Containerfile creates `/data/uploads` owned by `app`)
  - `web` (Caddy on 80/443, `DOMAIN` from `.env`)
- `.env.example`: `DOMAIN`, `POSTGRES_PASSWORD`, `GOOGLE_CLIENT_ID`, `INITIAL_USER_EMAILS`, `COOKIE_SECURE`, `DEV_LOGIN`, `BIND_ADDR`, `UPLOAD_DIR`, `DATABASE_URL` (dev)
- `scripts/backup.sh [dest_dir]`: `podman compose exec -T db pg_dump -U … -Fc` > `armada-YYYYmmdd-HHMM.dump`, plus a `tar czf` of the `uploads` volume (via `podman volume export` or `podman run --rm -v`). It keeps the last 14 backups.
- README in Indonesian: what Armada is, dev setup (dev-db on 5433, backend, frontend), first login (`INITIAL_USER_EMAILS`), deploy steps on a fresh server, backup and restore.

- [ ] **Step 1: Verify the build** `podman compose build`. Expected: both images build.
- [ ] **Step 2: Smoke test** with `DOMAIN=localhost` in a scratch `.env`: `podman compose up -d`, then `curl -k https://localhost/healthz` → `ok`, and `curl -k https://localhost/api/me` → 401 JSON.
- [ ] **Step 3: Backup check**: run `scripts/backup.sh /tmp/armada-bk` → one `.dump` and one `.tar.gz` file exist and are non-empty.
- [ ] **Step 4: Tear down** `podman compose down` (keep the volumes).
- [ ] **Step 5: Commit** `"deploy: compose, caddy, containers, backup script, README"`
