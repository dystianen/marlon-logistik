/** Whole-percent profit margin; `null` when there is no revenue. */
export function marginPercent(net: number, revenue: number): number | null {
  if (revenue <= 0) return null
  return Math.round((net / revenue) * 100)
}
