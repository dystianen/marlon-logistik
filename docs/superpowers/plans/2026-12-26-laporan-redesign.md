# Laporan Redesign Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans. Steps use checkbox (`- [ ]`) syntax.

**Goal:** Replace the tabbed Reports page with a reports home (summary + 6 report cards) and one detail page per report, readable on phones.
**Architecture:** `/reports` and `/reports/:type`. Period in the URL query via shared helpers. The existing report components are reused; each gets a phone card layout (`md:hidden`) next to its table (`hidden md:block`). Print forces the table layout.
**Tech Stack:** Vue 3, vue-router, vue-query, Tailwind v4 (existing).
**Spec:** `docs/superpowers/specs/2026-12-26-laporan-redesign-design.md`

## Global Constraints
- Report slugs: `laba-rugi, per-truk, daftar-do, piutang, pengeluaran, tahunan`. Titles: Laba Rugi, Per Truk, Daftar DO, Piutang, Pengeluaran, Tahunan.
- Period query: `month=YYYY-MM` (default this month, omitted) or `from`/`to`. Tahunan uses `year`.
- Excel slugs (backend): `profit-loss, vehicles, orders, receivables, spending, yearly, all`.

## Review Focus
1. **Revenue 0** → margin shows "–" (no NaN). Task 1 test.
2. **Unknown slug `/reports/xyz`** → redirect to `/reports`. Task 1 test (`reportBySlug` returns undefined) plus a router guard.
3. **Printing on a phone** prints the tables, not the cards. Task 3: `print:` variants, checked in the built CSS.
4. **Coming back from a detail** keeps the chosen period (query carried in the links). Task 1 round-trip test.
5. **A long plate or customer name** on narrow cards truncates instead of overflowing. Task 3 manual check at 360px.

### Task 1: Report registry and period helpers
**Files:** Create `frontend/src/features/reports/registry.ts`. Modify `frontend/src/shared/lib/filters.ts` (export `parseReportPeriod(q, defaultMonth): PeriodState` (no "all"), `reportPeriodQuery(p, defaultMonth)`). Create `frontend/src/shared/lib/money.ts` with `marginPercent(net, revenue): number | null`. Test: `frontend/tests/reports.test.ts`.
- `REPORTS: {slug, title, excel, icon, period: 'range'|'none'|'year'}[]` and `reportBySlug(slug)`.
- Tests: `marginPercent(11_890_000, 72_150_000) === 16`; `marginPercent(5, 0) === null`; `reportBySlug('per-truk')?.excel === 'vehicles'`; `reportBySlug('xyz') === undefined`; `reportPeriodQuery(parseReportPeriod({month:'2026-11'}, '2026-12'), '2026-12')` deep-equals `{month:'2026-11'}`; `period=all` parses to the default month.
- [ ] RED → implement → GREEN → commit `"reports: registry and period helpers"`

### Task 2: Reports home and detail shell
**Files:** Create `features/reports/ReportsHome.vue`, `ReportDetailPage.vue`, `DownloadSheet.vue`, `ReportPeriodButton.vue`. Modify `app/router.ts` (`reports` → home, `reports/:type` → detail with `beforeEnter` redirecting unknown slugs), and delete `ReportsPage.vue` and `PeriodPicker.vue`.
- Home: hero (net profit, Pendapatan, Biaya, Margin) from profit-loss. Tiles get their numbers from the vehicles/orders/receivables/spending queries already used by the reports (same vue-query keys).
- `DownloadSheet` props `{report: string|null /* excel slug */, printable: boolean, query: string}`. Actions: "Cetak / Simpan PDF" (`window.print()`), "Excel laporan ini" (`exportUrl`), "Excel semua laporan".
- Test `frontend/tests/reportsRouter.test.ts`: navigating to `/reports/xyz` ends at `/reports`; `/reports/per-truk?month=2026-11` keeps the query.
- [ ] RED → implement → GREEN (+ typecheck/lint) → commit `"reports: home with summary and report cards, detail pages"`

### Task 3: Phone-friendly report content
**Files:** Modify `ProfitLossReport.vue`, `VehiclesReport.vue`, `OrdersReport.vue`, `ReceivablesReport.vue`, `SpendingReport.vue`, `YearlyReport.vue`: add a card layout `md:hidden print:hidden`, and give the table wrappers `hidden md:block print:block`.
- Per Truk cards: plate, DO count, a profit bar (relative to the max absolute profit) and a collapsible breakdown. Tahunan: 12 month cards with revenue/profit and a bar. Daftar DO: compact cards. Piutang: grouped customer cards (already cards). Laba Rugi: the statement becomes a mobile-first list (no wide table).
- Check: `npm test && npm run typecheck && npm run lint && npm run build`, plus a manual check at 360/390 px and 1280 px.
- [ ] implement → verify → commit `"reports: card layouts on phones, tables on desktop and print"`
