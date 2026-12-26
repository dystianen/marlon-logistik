import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { api } from '@/shared/api/client'

export interface AppNotification {
  id: number
  userId: number
  kind: string
  title: string
  body: string
  url: string
  createdAt: string
  readAt: string | null
}

export interface NotificationPage {
  items: AppNotification[]
  unread: number
}

export const useNotifications = () =>
  useQuery({
    queryKey: ['notifications'],
    queryFn: () => api<NotificationPage>('GET', '/notifications?limit=30'),
    refetchInterval: 60_000,
    refetchOnWindowFocus: true,
  })

export function useNotificationMutations() {
  const qc = useQueryClient()
  const onSuccess = () => qc.invalidateQueries({ queryKey: ['notifications'] })
  return {
    markRead: useMutation({
      mutationFn: (id: number) => api('POST', `/notifications/${id}/read`),
      onSuccess,
    }),
    markAllRead: useMutation({
      mutationFn: () => api<{ updated: number }>('POST', '/notifications/read-all'),
      onSuccess,
    }),
  }
}
