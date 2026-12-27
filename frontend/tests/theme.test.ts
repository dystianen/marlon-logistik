import { describe, expect, it } from 'vitest'
import { resolveTheme } from '@/shared/lib/theme'

describe('resolveTheme', () => {
  it('keeps a fixed choice and follows the system otherwise', () => {
    expect(resolveTheme('dark', true)).toBe('dark')
    expect(resolveTheme('light', false)).toBe('light')
    expect(resolveTheme('system', true)).toBe('light')
    expect(resolveTheme('system', false)).toBe('dark')
  })
})
