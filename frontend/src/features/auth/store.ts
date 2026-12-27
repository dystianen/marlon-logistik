import { defineStore } from 'pinia'
import { computed, ref } from 'vue'
import { api, ApiError } from '@/shared/api/client'
import type { Owned, User } from '@/shared/api/types'

/** Staf may change their own records for this long. Matches the backend. */
export const EDIT_WINDOW_MS = 24 * 60 * 60 * 1000

export const useAuth = defineStore('auth', () => {
  const user = ref<User | null>(null)
  const checked = ref(false)

  /** Loads the signed-in user once; `null` when not signed in. */
  async function ensure(): Promise<User | null> {
    if (checked.value) return user.value
    try {
      user.value = await api<User>('GET', '/me')
    } catch (e) {
      if (!(e instanceof ApiError && e.status === 401)) throw e
      user.value = null
    }
    checked.value = true
    return user.value
  }

  function setUser(u: User | null) {
    user.value = u
    checked.value = true
  }

  const isAdmin = computed(() => user.value?.role === 'admin')

  /**
   * Whether the signed-in user may change or delete `rec`: admins always, staf only for
   * records they added themselves in the last 24 hours. The server enforces the same rule.
   */
  function canEdit(rec: Owned | null | undefined): boolean {
    if (isAdmin.value) return true
    if (!rec || !user.value || rec.createdBy !== user.value.id || !rec.createdAt) return false
    return Date.now() - Date.parse(rec.createdAt) < EDIT_WINDOW_MS
  }

  async function logout() {
    await api('POST', '/auth/logout')
    setUser(null)
  }

  return { user, checked, isAdmin, canEdit, ensure, setUser, logout }
})
