import { describe, expect, it } from 'vitest'
import { relativeTime } from '@/shared/lib/relativeTime'

const now = new Date('2026-12-26T10:00:00+07:00')
const ago = (ms: number) => new Date(now.getTime() - ms).toISOString()

describe('relativeTime', () => {
  it('describes recent moments', () => {
    expect(relativeTime(ago(30_000), now)).toBe('baru saja')
    expect(relativeTime(ago(5 * 60_000), now)).toBe('5 mnt lalu')
    expect(relativeTime(ago(3 * 3_600_000), now)).toBe('3 jam lalu')
  })
  it('says kemarin for the previous day', () => {
    expect(relativeTime(ago(24 * 3_600_000), now)).toBe('kemarin')
  })
  it('falls back to the date', () => {
    expect(relativeTime(ago(5 * 24 * 3_600_000), now)).toBe('21 Des 2026')
  })
})
