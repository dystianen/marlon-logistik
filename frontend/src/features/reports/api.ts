import { useQuery } from '@tanstack/vue-query'
import { computed, type MaybeRefOrGetter, toValue } from 'vue'
import { api } from '@/shared/api/client'
import { type PeriodParams, periodQuery } from '@/shared/lib/date'

/** GET `/reports/<name>?<period>`; refetched when the period changes. */
export const useReport = <T>(name: string, period: MaybeRefOrGetter<PeriodParams>) =>
  useQuery({
    queryKey: computed(() => ['reports', name, toValue(period)]),
    queryFn: () => api<T>('GET', `/reports/${name}?${periodQuery(toValue(period))}`),
  })
