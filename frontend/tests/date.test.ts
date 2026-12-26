import { describe, expect, it } from 'vitest'
import { formatDate, monthLabel, monthParam, periodQuery, todayIso } from '@/shared/lib/date'

describe('date helpers', () => {
  it('formats ISO dates in Indonesian', () => {
    expect(formatDate('2026-12-26')).toBe('26 Des 2026')
    expect(formatDate('2026-05-01')).toBe('1 Mei 2026')
  })
  it('builds a month param', () => {
    expect(monthParam(new Date(2026, 11, 26))).toBe('2026-12')
    expect(monthParam(new Date(2027, 0, 1))).toBe('2027-01')
  })
  it('labels a month', () => {
    expect(monthLabel('2026-12')).toBe('Desember 2026')
  })
  it('returns today as ISO in local time', () => {
    expect(todayIso(new Date(2026, 11, 5, 23, 59))).toBe('2026-12-05')
  })
})

describe('periodQuery', () => {
  it('uses month when given', () => {
    expect(periodQuery({ month: '2026-12' })).toBe('month=2026-12')
  })
  it('uses a date range otherwise', () => {
    expect(periodQuery({ from: '2026-12-01', to: '2026-12-15' })).toBe(
      'from=2026-12-01&to=2026-12-15',
    )
  })
})
