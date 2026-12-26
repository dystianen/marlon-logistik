import { describe, expect, it } from 'vitest'
import {
  activeOrderFilters,
  expenseApiParams,
  orderApiParams,
  orderQuery,
  parseExpenseQuery,
  parseOrderQuery,
} from '@/shared/lib/filters'

const DEF = '2026-12'

describe('order filters in the URL', () => {
  it('round-trips every field', () => {
    const q = {
      status: 'diterima',
      vehicle: '3',
      customer: '5',
      shortage: '1',
      month: '2026-11',
      q: 'maju',
    }
    expect(orderQuery(parseOrderQuery(q, DEF), DEF)).toEqual(q)
  })
  it('omits the default month and empty fields', () => {
    expect(orderQuery(parseOrderQuery({}, DEF), DEF)).toEqual({})
  })
  it('keeps "all time" and ranges', () => {
    expect(parseOrderQuery({ period: 'all' }, DEF).month).toBeNull()
    const r = parseOrderQuery({ from: '2026-12-01', to: '2026-12-15' }, DEF)
    expect([r.month, r.from, r.to]).toEqual([null, '2026-12-01', '2026-12-15'])
    expect(orderQuery(r, DEF)).toEqual({ from: '2026-12-01', to: '2026-12-15' })
  })
  it('parseOrderQuery ignores junk', () => {
    const s = parseOrderQuery(
      { status: 'foo', vehicle: 'abc', customer: '-1', month: '2026-99' },
      DEF,
    )
    expect([s.status, s.vehicleId, s.customerId, s.month]).toEqual([null, null, null, DEF])
  })
  it('turns a month into a date range for the API', () => {
    const p = orderApiParams(parseOrderQuery({ month: '2026-02', status: 'lunas' }, DEF))
    expect(p).toMatchObject({ from: '2026-02-01', to: '2026-02-28', status: 'lunas' })
  })
  it('counts active filters without the period', () => {
    const s = parseOrderQuery(
      { status: 'berangkat', vehicle: '2', shortage: '1', month: '2026-01' },
      DEF,
    )
    expect(activeOrderFilters(s).map((f) => f.key)).toEqual(['status', 'vehicleId', 'shortage'])
  })
})

describe('expense filters', () => {
  it('parses and builds API params', () => {
    const s = parseExpenseQuery({ category: '4', vehicle: '1', period: 'all' }, DEF)
    expect(s).toMatchObject({ categoryId: 4, vehicleId: 1, month: null })
    expect(expenseApiParams(s)).toEqual({ categoryId: 4, vehicleId: 1, from: null, to: null })
  })
})
