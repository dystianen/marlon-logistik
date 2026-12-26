import { defineStore } from 'pinia'
import { ref } from 'vue'
import { api, ApiError } from '@/shared/api/client'
import type { User } from '@/shared/api/types'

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

  async function logout() {
    await api('POST', '/auth/logout')
    setUser(null)
  }

  return { user, checked, ensure, setUser, logout }
})
