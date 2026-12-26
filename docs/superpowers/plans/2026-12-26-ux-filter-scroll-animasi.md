# Filter, Infinite Scroll, Animasi, Poppins — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Make the DO and expense lists paginated with a filter sheet kept in the URL, add cash-tracker-style motion, and switch the font to Poppins.

**Architecture:** The backend adds keyset paging (`cursor = "<date>_<id>"`) plus a whole-filter summary to the order and expense lists. The frontend gets a generic `useInfiniteList` (vue-query `useInfiniteQuery` + IntersectionObserver), URL-query filter (de)serializers, a reusable `FilterSheet`, and CSS motion tokens/utilities used by the layout, Modal and lists.

**Tech Stack:** existing Armada stack. Adds `@fontsource/poppins`.

**Spec:** `docs/superpowers/specs/2026-12-26-ux-filter-scroll-animasi-design.md`

## Global Constraints
- Page size **30**; order is `date DESC, id DESC`; cursor format `"YYYY-MM-DD_<id>"`. An invalid cursor → 422 "Cursor tidak valid".
- Order summary: `count` = all matching DOs (cancelled included), `profit` = sum of non-batal profit. Expense list keeps `total` = sum over the whole filter and adds `count`.
- Motion tokens: `--ease-out: cubic-bezier(.22,1,.36,1)`, `--ease-spring: cubic-bezier(.34,1.56,.64,1)`, durations 160/240/360 ms, page 280 ms, stagger 40 ms capped at 6. Everything is off under `prefers-reduced-motion`.
- Font: Poppins 400/500/600/700. Money keeps `tabular-nums`.

## Review Focus
1. **A new DO is created while scrolling**: no duplicate or skipped rows (keyset, not offset). Test in Task 1 (`new_order_does_not_shift_pages`).
2. **Many DOs on the same date**: the cursor tie-breaks on id, so none are lost. Test in Task 1 (`same_date_rows_all_returned`).
3. **A hand-edited or garbage URL query** (`?status=foo&vehicle=abc`): it is ignored, not crashed. Test in Task 2 (`parseOrderQuery ignores junk`).
4. **Returning from a DO detail**: the filters are still applied, because they live in the URL. Covered by the Task 2 round-trip test.
5. **The summary shows the whole filter, not just the loaded page.** Test in Task 1 (`summary_covers_all_pages`).

---

### Task 1: Backend paging and summary
**Files:** Modify `backend/src/domain/orders.rs`, `backend/src/api/orders.rs`, `backend/src/api/mod.rs`, `backend/src/domain/expenses.rs`. Test: `backend/tests/api_paging.rs`.

**Interfaces (produces):**
- `GET /api/orders/page?<OrderFilter>&limit=30&cursor=` → `{items: OrderView[], nextCursor: string|null, summary: {count, profit}}`
- `GET /api/expenses?…&limit=&cursor=` → `{items, total, count, nextCursor}`. When `limit` is absent, the behaviour is unchanged (all rows, `nextCursor: null`).
- `orders::page(conn, f: &OrderFilter, limit: i64, cursor: Option<(NaiveDate, i64)>) -> AppResult<OrderPage>`; `parse_cursor(&str) -> AppResult<(NaiveDate, i64)>`

- [ ] **Step 1: Failing tests** (`api_paging.rs`):
  - `pages_cover_all_rows_once`: 65 DOs → pages of 30/30/5, union of ids = 65 unique, `nextCursor` null on the last page.
  - `same_date_rows_all_returned`: 35 DOs on one date with limit 30 → 30 + 5.
  - `new_order_does_not_shift_pages`: load page 1, create a DO dated today, load page 2 with the cursor → no id from page 1 appears.
  - `summary_covers_all_pages`: `summary.count == 65` and profit = the sum of all non-batal profits, with filters applied (`status=dibuat` narrows it).
  - `bad_cursor_422`.
  - `expenses_paged_total_is_whole_filter`: 40 expenses, limit 30 → 30 items, `count 40`, `total` = the sum of all 40, and the next page has 10.
- [ ] **Step 2: Run** `cargo test --test api_paging`. Expected: FAIL.
- [ ] **Step 3: Implement.** Keyset predicate `(x.date, x.id) < ($d, $id)`. The summary is one aggregate over the same filter without the cursor.
- [ ] **Step 4: Run** `cargo test && cargo clippy --all-targets -- -D warnings`. Expected: clean.
- [ ] **Step 5: Commit** `"api: keyset paging and summaries for orders and expenses"`

### Task 2: Filter state in the URL and the infinite list composable
**Files:** Create `frontend/src/shared/lib/filters.ts`, `frontend/src/shared/lib/useInfiniteList.ts`, `frontend/src/shared/ui/InfiniteSentinel.vue`. Test: `frontend/tests/filters.test.ts`.

**Interfaces:**
- `OrderFilterState { q: string; month: string|null; from: string|null; to: string|null; status: DoStatus|null; vehicleId: number|null; customerId: number|null; shortage: boolean }`
- `parseOrderQuery(q: LocationQuery, defaultMonth: string): OrderFilterState`, `orderQuery(s): Record<string,string>` (omits defaults), `orderApiParams(s)` (month → from/to via `monthRange`), `activeOrderFilters(s): {key, label}[]` (labels resolved later by the page). Same trio for expenses: `ExpenseFilterState {month, from, to, categoryId, vehicleId}`.
- Periods: `month` = a specific month, `month: null` with `from`/`to` = a range, all null = all time (`?period=all`).
- `useInfiniteList<T>(key: () => unknown[], fetchPage: (cursor: string|null) => Promise<{items: T[]; nextCursor: string|null}>)` → `{items: ComputedRef<T[]>, data, isPending, isFetchingNextPage, hasNextPage, fetchNextPage}`. `InfiniteSentinel` (prop `loading`, `done`) emits `visible` through IntersectionObserver and shows "Memuat…" or "Semua data sudah tampil".

- [ ] **Step 1: Failing tests:** round trip `orderQuery(parseOrderQuery(q))` keeps `status=diterima&vehicle=3&customer=5&shortage=1&month=2026-11`; the default month is omitted from the query; `?period=all` → month null; `parseOrderQuery ignores junk` (`status=foo`, `vehicle=abc` → null); `orderApiParams({month:'2026-02'})` gives from `2026-02-01` to `2026-02-28`; `activeOrderFilters` counts 3 for status + vehicle + shortage (the period is not counted).
- [ ] **Step 2: Run** `npm test`. Expected: FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run** `npm test && npm run typecheck`. Expected: pass.
- [ ] **Step 5: Commit** `"frontend: URL filter state and infinite list helpers"`

### Task 3: Filter sheet and paged DO / expense pages
**Files:** Create `frontend/src/shared/ui/FilterSheet.vue` (Modal + Terapkan/Reset footer, draft state copied on open), `frontend/src/shared/ui/FilterChips.vue`, `frontend/src/shared/ui/PeriodField.vue` (Bulan/Rentang/Semua). Modify `features/orders/OrdersPage.vue`, `features/expenses/ExpensesPage.vue`, `features/orders/api.ts`, `features/expenses/api.ts`. Test: `frontend/tests/filterSheet.test.ts`.
- Orders: the top row is search (debounced 300 ms, written to the URL with `router.replace`) plus a `Filter` button with a count badge. Chips sit below. The summary line uses the server `summary`. The list uses `useInfiniteList` with the endpoint `/orders/page`.
- Expenses: the same pattern. The hero total uses the server `total`/`count`.

- [ ] **Step 1: Failing test:** FilterSheet changes a draft value without emitting. **Terapkan** emits `apply` with the draft. **Reset** emits `apply` with the defaults. Closing without Terapkan emits nothing.
- [ ] **Step 2: Run** the test. Expected: FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run** `npm test && npm run typecheck && npm run lint`. Expected: pass. Manual at 390px: filter by truck → chip shown → open a DO → back → filter still applied; scrolling loads the next 30.
- [ ] **Step 5: Commit** `"frontend: filter sheet and infinite scroll for DO and expenses"`

### Task 4: Motion and Poppins
**Files:** Modify `frontend/src/styles/main.css` (tokens, `reveal`/`stagger`/`press`/`skeleton` utilities, reduced-motion block), `layouts/AppLayout.vue` (`<Transition name="page" mode="out-in">` keyed on `route.path`), `shared/ui/Modal.vue` (backdrop fade + panel slide-up with spring; desktop scale-in), `layouts/BottomNav.vue` (sliding active indicator), `shared/ui/AppButton.vue` (press scale), list/card containers on the dashboard, orders, vehicles, expenses (add `stagger`), `package.json` (`@fontsource/poppins`). Test: `frontend/tests/motion.test.ts`.

**Interfaces:** `shared/lib/motion.ts`: `prefersReducedMotion(): boolean` and `motionMs(ms): number` (0 when reduced). `navIndicatorStyle(index: number, count: number): {transform: string; width: string}`.

- [ ] **Step 1: Failing tests:** `motionMs(280)` is 280 normally and 0 under a stubbed `matchMedia` reduce. `navIndicatorStyle(2, 5)` → `{transform:'translateX(200%)', width:'20%'}`.
- [ ] **Step 2: Run** the test. Expected: FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run** `npm test && npm run typecheck && npm run lint && npm run build`. Expected: pass, and the built CSS contains `Poppins`. Manual: page change fades and rises, cards stagger in, the bottom sheet slides up, the nav pill slides.
- [ ] **Step 5: Commit** `"frontend: page transitions, staggered reveal, sheet motion, Poppins"`
