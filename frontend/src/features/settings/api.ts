import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { api } from '@/shared/api/client'
import type { BusinessSettings, User } from '@/shared/api/types'

export const useSettings = () =>
  useQuery({ queryKey: ['settings'], queryFn: () => api<BusinessSettings>('GET', '/settings') })

export const useUsers = () =>
  useQuery({ queryKey: ['users'], queryFn: () => api<User[]>('GET', '/users') })

export function useSettingsMutations() {
  const qc = useQueryClient()
  return {
    saveSettings: useMutation({
      mutationFn: (s: BusinessSettings) => api<BusinessSettings>('PUT', '/settings', s),
      onSuccess: () =>
        Promise.all([
          qc.invalidateQueries({ queryKey: ['settings'] }),
          qc.invalidateQueries({ queryKey: ['config'] }),
        ]),
    }),
    addUser: useMutation({
      mutationFn: (email: string) => api<User>('POST', '/users', { email }),
      onSuccess: () => qc.invalidateQueries({ queryKey: ['users'] }),
    }),
    removeUser: useMutation({
      mutationFn: (id: number) => api('DELETE', `/users/${id}`),
      onSuccess: () => qc.invalidateQueries({ queryKey: ['users'] }),
    }),
  }
}
