import { afterEach, describe, expect, it, vi } from 'vitest'
import { motionMs, navIndicatorStyle } from '@/shared/lib/motion'

afterEach(() => vi.unstubAllGlobals())

describe('motion', () => {
  it('keeps durations unless reduced motion is requested', () => {
    vi.stubGlobal('matchMedia', () => ({ matches: false }))
    expect(motionMs(280)).toBe(280)
    vi.stubGlobal('matchMedia', (q: string) => ({ matches: q.includes('reduce') }))
    expect(motionMs(280)).toBe(0)
  })
  it('positions the bottom-nav indicator', () => {
    expect(navIndicatorStyle(2, 5)).toEqual({ transform: 'translateX(200%)', width: '20%' })
    expect(navIndicatorStyle(-1, 5)).toEqual({
      transform: 'translateX(0%)',
      width: '20%',
      opacity: '0',
    })
  })
})
