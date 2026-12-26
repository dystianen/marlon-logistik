import { describe, expect, it } from 'vitest'
import { exportUrl, monthRange, periodLabel } from '@/shared/lib/date'

describe('monthRange', () => {
  it('covers the whole month', () => {
    expect(monthRange('2026-12')).toEqual({ from: '2026-12-01', to: '2026-12-31' })
    expect(monthRange('2028-02')).toEqual({ from: '2028-02-01', to: '2028-02-29' })
  })
})

describe('periodLabel', () => {
  it('names a month or a range', () => {
    expect(periodLabel({ month: '2026-12' })).toBe('Desember 2026')
    expect(periodLabel({ from: '2026-12-01', to: '2026-12-15' })).toBe('1 Des 2026 – 15 Des 2026')
  })
})

describe('exportUrl', () => {
  it('builds the Excel download link', () => {
    expect(exportUrl('all', { month: '2026-12' })).toBe(
      '/api/reports/export.xlsx?report=all&month=2026-12',
    )
  })
})
