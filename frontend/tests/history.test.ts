import { describe, expect, it } from 'vitest'
import { changedFields, describeValue, entityLabel } from '@/shared/lib/diff'

describe('changedFields', () => {
  it('lists only keys whose values differ', () => {
    expect(
      changedFields(
        { plate: 'B 1', kind: 'Fuso', year: 2019 },
        { plate: 'B 2', kind: 'Fuso', year: 2019 },
      ),
    ).toEqual([{ key: 'plate', before: 'B 1', after: 'B 2' }])
  })
  it('compares nested values by content', () => {
    expect(changedFields({ items: [{ name: 'Semen' }] }, { items: [{ name: 'Semen' }] })).toEqual(
      [],
    )
  })
  it('lists every field of a created record', () => {
    expect(changedFields(null, { email: 'b@x.id', name: null })).toEqual([
      { key: 'email', before: undefined, after: 'b@x.id' },
    ])
  })
  it('lists every field of a deleted record', () => {
    expect(changedFields({ amount: 5000 }, null)).toEqual([
      { key: 'amount', before: 5000, after: undefined },
    ])
  })
})

describe('labels', () => {
  it('names entities in Indonesian', () => {
    expect(entityLabel('order')).toBe('DO')
    expect(entityLabel('vehicle_tax')).toBe('Pajak kendaraan')
  })
  it('describes values', () => {
    expect(describeValue(true)).toBe('Ya')
    expect(describeValue(null)).toBe('–')
    expect(describeValue({ id: 1, plate: 'B 1' })).toBe('B 1')
  })
})

describe('sentence labels', () => {
  it('keeps acronyms upper-case', async () => {
    const { entityInSentence, fieldLabel } = await import('@/shared/lib/diff')
    expect(entityInSentence('order')).toBe('DO')
    expect(entityInSentence('payment')).toBe('pembayaran')
    expect(fieldLabel('departureCost')).toBe('Modal berangkat')
  })
})
