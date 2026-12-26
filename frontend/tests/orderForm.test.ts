import { describe, expect, it } from 'vitest'
import { validateOrderForm } from '@/features/orders/validate'

const base = {
  vehicleId: 1 as number | null,
  customerName: 'PT Maju',
  price: 5000000 as number | null,
}

describe('validateOrderForm', () => {
  it('accepts a complete form', () => {
    expect(validateOrderForm(base)).toBeNull()
  })
  it('requires a price (an empty field is not Rp 0)', () => {
    expect(validateOrderForm({ ...base, price: null })).toBe('Isi harga ke customer')
  })
  it('allows a price of 0 typed on purpose', () => {
    expect(validateOrderForm({ ...base, price: 0 })).toBeNull()
  })
  it('requires a truck and a customer', () => {
    expect(validateOrderForm({ ...base, vehicleId: null })).toBe('Pilih truk dulu')
    expect(validateOrderForm({ ...base, customerName: '  ' })).toBe('Isi nama customer')
  })
})
