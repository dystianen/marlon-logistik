import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { api } from '@/shared/api/client'
import type { BusinessSettings, User, UserRole } from '@/shared/api/types'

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
      mutationFn: (u: { email: string; name: string; password: string; role: UserRole }) =>
        api<User>('POST', '/users', u),
      onSuccess: () => qc.invalidateQueries({ queryKey: ['users'] }),
    }),
    setPassword: useMutation({
      mutationFn: (p: { id: number; password: string }) =>
        api('PUT', `/users/${p.id}/password`, { password: p.password }),
    }),
    setRole: useMutation({
      mutationFn: (p: { id: number; role: UserRole }) =>
        api<User>('PUT', `/users/${p.id}/role`, { role: p.role }),
      onSuccess: () => qc.invalidateQueries({ queryKey: ['users'] }),
    }),
    removeUser: useMutation({
      mutationFn: (id: number) => api('DELETE', `/users/${id}`),
      onSuccess: () => qc.invalidateQueries({ queryKey: ['users'] }),
    }),
  }
}
