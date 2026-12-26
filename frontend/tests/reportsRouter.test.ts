import { describe, expect, it } from 'vitest'
import { reportGuard } from '@/features/reports/registry'

describe('report detail route guard', () => {
  it('sends unknown reports back to the reports home, keeping the period', () => {
    expect(reportGuard({ params: { type: 'xyz' }, query: { month: '2026-11' } })).toEqual({
      path: '/reports',
      query: { month: '2026-11' },
    })
  })
  it('lets known reports through', () => {
    expect(reportGuard({ params: { type: 'per-truk' }, query: {} })).toBe(true)
  })
})
