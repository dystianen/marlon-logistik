import { computed } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { monthParam, periodLabel } from '@/shared/lib/date'
import { parseReportPeriod, type PeriodState, reportPeriodQuery } from '@/shared/lib/filters'

/** The report period lives in the URL so it survives going home ↔ detail and back. */
export function useReportPeriod() {
  const route = useRoute()
  const router = useRouter()
  const thisMonth = monthParam(new Date())

  const period = computed(() => parseReportPeriod(route.query, thisMonth))
  const query = computed(() => {
    const q: Record<string, string> = reportPeriodQuery(period.value, thisMonth)
    if (typeof route.query.year === 'string') q.year = route.query.year
    return q
  })
  const label = computed(() => periodLabel(period.value))
  const year = computed(() => {
    const y = Number(route.query.year)
    if (Number.isInteger(y) && y >= 2000 && y <= 2100) return y
    return Number((period.value.month ?? period.value.from ?? thisMonth).slice(0, 4))
  })

  function setPeriod(p: PeriodState) {
    void router.replace({
      query: {
        ...reportPeriodQuery(p, thisMonth),
        ...(route.query.year ? { year: String(route.query.year) } : {}),
      },
    })
  }
  function setYear(y: number) {
    void router.replace({ query: { ...query.value, year: String(y) } })
  }
  return { period, query, label, year, setPeriod, setYear }
}
