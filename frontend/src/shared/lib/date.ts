const MONTHS_SHORT = [
  'Jan',
  'Feb',
  'Mar',
  'Apr',
  'Mei',
  'Jun',
  'Jul',
  'Agu',
  'Sep',
  'Okt',
  'Nov',
  'Des',
]
const MONTHS = [
  'Januari',
  'Februari',
  'Maret',
  'April',
  'Mei',
  'Juni',
  'Juli',
  'Agustus',
  'September',
  'Oktober',
  'November',
  'Desember',
]

const pad = (n: number) => String(n).padStart(2, '0')

/** `"2026-12-26"` → `"26 Des 2026"`. */
export function formatDate(iso: string): string {
  const [y, m, d] = iso.slice(0, 10).split('-').map(Number)
  return `${d} ${MONTHS_SHORT[m - 1]} ${y}`
}

/** Date and time of an ISO timestamp in local time: `"26 Des 2026, 14.05"`. */
export function formatDateTime(iso: string): string {
  const d = new Date(iso)
  return `${d.getDate()} ${MONTHS_SHORT[d.getMonth()]} ${d.getFullYear()}, ${pad(d.getHours())}.${pad(d.getMinutes())}`
}

/** `Date` → `"2026-12"`. */
export function monthParam(d: Date): string {
  return `${d.getFullYear()}-${pad(d.getMonth() + 1)}`
}

/** `"2026-12"` → `"Desember 2026"`. */
export function monthLabel(month: string): string {
  const [y, m] = month.split('-').map(Number)
  return `${MONTHS[m - 1]} ${y}`
}

/** Today (local time) as `"YYYY-MM-DD"`. */
export function todayIso(now = new Date()): string {
  return `${now.getFullYear()}-${pad(now.getMonth() + 1)}-${pad(now.getDate())}`
}

/** `"2026-12"` shifted by `delta` months. */
export function shiftMonth(month: string, delta: number): string {
  const [y, m] = month.split('-').map(Number)
  return monthParam(new Date(y, m - 1 + delta, 1))
}

export interface PeriodParams {
  month?: string
  from?: string
  to?: string
}

/** Query string for report endpoints. */
export function periodQuery(p: PeriodParams): string {
  if (p.month) return `month=${p.month}`
  return `from=${p.from ?? ''}&to=${p.to ?? ''}`
}

/** "Selamat pagi/siang/sore/malam" for the hour of `now`. */
export function greeting(now = new Date()): string {
  const h = now.getHours()
  if (h < 11) return 'Selamat pagi'
  if (h < 15) return 'Selamat siang'
  if (h < 18) return 'Selamat sore'
  return 'Selamat malam'
}
