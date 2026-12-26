import { describe, expect, it } from 'vitest'
import { REPORTS, reportBySlug } from '@/features/reports/registry'
import { parseReportPeriod, reportPeriodQuery } from '@/shared/lib/filters'
import { marginPercent } from '@/shared/lib/money'

describe('marginPercent', () => {
  it('rounds the profit margin', () => {
    expect(marginPercent(11_890_000, 72_150_000)).toBe(16)
    expect(marginPercent(-800_000, 9_000_000)).toBe(-9)
  })
  it('has no margin without revenue', () => {
    expect(marginPercent(5, 0)).toBeNull()
  })
})

describe('report registry', () => {
  it('lists the six reports in order', () => {
    expect(REPORTS.map((r) => r.slug)).toEqual([
      'laba-rugi',
      'per-truk',
      'daftar-do',
      'piutang',
      'pengeluaran',
      'tahunan',
    ])
  })
  it('maps slugs to Excel report names', () => {
    expect(reportBySlug('per-truk')?.excel).toBe('vehicles')
    expect(reportBySlug('piutang')?.period).toBe('none')
    expect(reportBySlug('xyz')).toBeUndefined()
  })
})

describe('report period in the URL', () => {
  it('round-trips a month and omits the default', () => {
    expect(
      reportPeriodQuery(parseReportPeriod({ month: '2026-11' }, '2026-12'), '2026-12'),
    ).toEqual({ month: '2026-11' })
    expect(reportPeriodQuery(parseReportPeriod({}, '2026-12'), '2026-12')).toEqual({})
  })
  it('keeps a range and has no all-time option', () => {
    const r = parseReportPeriod({ from: '2026-12-01', to: '2026-12-15' }, '2026-12')
    expect(reportPeriodQuery(r, '2026-12')).toEqual({ from: '2026-12-01', to: '2026-12-15' })
    expect(parseReportPeriod({ period: 'all' }, '2026-12').month).toBe('2026-12')
  })
})
