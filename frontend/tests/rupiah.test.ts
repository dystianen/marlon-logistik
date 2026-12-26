import { describe, expect, it } from 'vitest'
import { formatRupiah, groupDigits, parseRupiah } from '@/shared/lib/rupiah'

describe('parseRupiah', () => {
  it('reads dotted thousands typed on a phone', () => {
    expect(parseRupiah('1.500.000')).toBe(1500000)
  })
  it('ignores the Rp prefix and spaces', () => {
    expect(parseRupiah('Rp 2.000')).toBe(2000)
  })
  it('returns null for empty or non-numeric input', () => {
    expect(parseRupiah('')).toBeNull()
    expect(parseRupiah('abc')).toBeNull()
  })
  it('keeps a leading minus', () => {
    expect(parseRupiah('-5.000')).toBe(-5000)
  })
})

describe('formatRupiah', () => {
  it('groups thousands with dots', () => {
    expect(formatRupiah(1500000)).toBe('Rp 1.500.000')
    expect(formatRupiah(0)).toBe('Rp 0')
  })
  it('puts the minus sign before Rp', () => {
    expect(formatRupiah(-800000)).toBe('−Rp 800.000')
  })
})

describe('groupDigits', () => {
  it('formats digits for an input field', () => {
    expect(groupDigits('1500000')).toBe('1.500.000')
    expect(groupDigits('')).toBe('')
  })
})
