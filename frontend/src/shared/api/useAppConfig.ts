import { useQuery } from '@tanstack/vue-query'
import { computed } from 'vue'
import { api } from './client'
import type { AppConfig } from './types'

/** Public app config (login options, business name). Shared cache key: `['config']`. */
export const useAppConfig = () =>
  useQuery({
    queryKey: ['config'],
    queryFn: () => api<AppConfig>('GET', '/config'),
    staleTime: 5 * 60_000,
    retry: 1,
  })

/** The business name shown as the app name; "Armada" until it is known. */
export function useBusinessName() {
  const { data } = useAppConfig()
  return computed(() => data.value?.businessName?.trim() || 'Armada')
}
