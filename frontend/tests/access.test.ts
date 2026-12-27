import { createPinia, setActivePinia } from 'pinia'
import { beforeEach, describe, expect, it } from 'vitest'
import { useAuth } from '@/features/auth/store'

const hoursAgo = (h: number) => new Date(Date.now() - h * 3_600_000).toISOString()

describe('canEdit', () => {
  beforeEach(() => setActivePinia(createPinia()))

  it('lets admins change anything', () => {
    const auth = useAuth()
    auth.setUser({ id: 1, email: 'a@x.id', name: null, role: 'admin' })
    expect(auth.isAdmin).toBe(true)
    expect(auth.canEdit({ createdBy: 2, createdAt: hoursAgo(100) })).toBe(true)
    expect(auth.canEdit({})).toBe(true)
  })

  it('lets staf change only their own records for 24 hours', () => {
    const auth = useAuth()
    auth.setUser({ id: 5, email: 's@x.id', name: null, role: 'staf' })
    expect(auth.isAdmin).toBe(false)
    expect(auth.canEdit({ createdBy: 5, createdAt: hoursAgo(2) })).toBe(true)
    expect(auth.canEdit({ createdBy: 5, createdAt: hoursAgo(25) })).toBe(false)
    expect(auth.canEdit({ createdBy: 6, createdAt: hoursAgo(1) })).toBe(false)
    expect(auth.canEdit({ createdBy: null, createdAt: hoursAgo(1) })).toBe(false)
    expect(auth.canEdit(null)).toBe(false)
  })
})
