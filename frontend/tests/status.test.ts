import { describe, expect, it } from 'vitest'
import { paymentLabel, statusLabel, statusTone, taxKindLabel } from '@/shared/lib/status'

describe('status labels', () => {
  it('labels DO statuses', () => {
    expect(statusLabel('lunas')).toBe('Lunas')
    expect(statusLabel('berangkat')).toBe('Berangkat')
  })
  it('maps tones', () => {
    expect(statusTone('batal')).toBe('danger')
    expect(statusTone('lunas')).toBe('success')
    expect(statusTone('dibuat')).toBe('neutral')
  })
  it('labels payments and taxes', () => {
    expect(paymentLabel('sebagian')).toBe('Sebagian')
    expect(taxKindLabel('stnk_5_tahunan')).toBe('STNK 5 tahunan')
  })
})
