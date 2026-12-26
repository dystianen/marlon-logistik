/** `"1500000"` → `"1.500.000"` (for input fields, no "Rp"). */
export function groupDigits(digits: string): string {
  if (!digits) return ''
  return digits.replace(/\B(?=(\d{3})+(?!\d))/g, '.')
}

/** `1500000` → `"Rp 1.500.000"`, `-800000` → `"−Rp 800.000"`. */
export function formatRupiah(n: number): string {
  const body = `Rp ${groupDigits(String(Math.abs(Math.trunc(n))))}`
  return n < 0 ? `−${body}` : body
}

/** Short form for tight spaces: `48.250.000` → `"Rp 48,3 jt"`. */
export function formatRupiahShort(n: number): string {
  const abs = Math.abs(n)
  const sign = n < 0 ? '−' : ''
  if (abs >= 1_000_000_000) return `${sign}Rp ${(abs / 1e9).toFixed(1).replace('.', ',')} M`
  if (abs >= 1_000_000) return `${sign}Rp ${(abs / 1e6).toFixed(1).replace('.', ',')} jt`
  return formatRupiah(n)
}

/** Digits typed by a person (`"Rp 1.500.000"`) → `1500000`; `null` when there are none. */
export function parseRupiah(s: string): number | null {
  const negative = s.trim().startsWith('-')
  const digits = s.replace(/\D/g, '')
  if (!digits) return null
  const n = Number(digits)
  return negative ? -n : n
}
