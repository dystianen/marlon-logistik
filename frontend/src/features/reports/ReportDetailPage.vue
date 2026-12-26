<script setup lang="ts">
import { CalendarDays, ChevronLeft, ChevronRight } from 'lucide-vue-next'
import { computed } from 'vue'
import { formatDate, periodQuery, todayIso } from '@/shared/lib/date'
import PageHeader from '@/shared/ui/PageHeader.vue'
import DownloadSheet from './DownloadSheet.vue'
import OrdersReport from './OrdersReport.vue'
import PrintHeader from './PrintHeader.vue'
import ProfitLossReport from './ProfitLossReport.vue'
import ReceivablesReport from './ReceivablesReport.vue'
import { reportBySlug } from './registry'
import ReportPeriodButton from './ReportPeriodButton.vue'
import SpendingReport from './SpendingReport.vue'
import { useReportPeriod } from './useReportPeriod'
import VehiclesReport from './VehiclesReport.vue'
import YearlyReport from './YearlyReport.vue'

const props = defineProps<{ type: string }>()
const report = computed(() => reportBySlug(props.type)!)
const { period, query, label, year, setYear } = useReportPeriod()

const COMPONENTS = {
  'laba-rugi': ProfitLossReport,
  'per-truk': VehiclesReport,
  'daftar-do': OrdersReport,
  piutang: ReceivablesReport,
  pengeluaran: SpendingReport,
} as const

const exportQuery = computed(() =>
  report.value.period === 'year' ? `year=${year.value}` : periodQuery(period.value),
)
const printPeriod = computed(() => {
  if (report.value.period === 'none') return `per ${formatDate(todayIso())}`
  if (report.value.period === 'year') return `Januari – Desember ${year.value}`
  return label.value
})
const printTitle = computed(() =>
  report.value.period === 'year'
    ? `${report.value.printTitle} ${year.value}`
    : report.value.printTitle,
)
</script>

<template>
  <PageHeader :title="report.title" class="no-print">
    <template #actions>
      <DownloadSheet :report="report.excel" :query="exportQuery" printable />
    </template>
  </PageHeader>
  <RouterLink
    :to="{ path: '/reports', query }"
    class="no-print -mt-2 mb-4 inline-flex items-center gap-1 text-sm font-semibold text-primary-700"
  >
    <ChevronLeft class="size-4" />Semua laporan
  </RouterLink>
  <PrintHeader :title="printTitle" :period="printPeriod" />

  <div class="no-print mb-4">
    <ReportPeriodButton v-if="report.period === 'range'" />
    <span
      v-else-if="report.period === 'none'"
      class="inline-flex h-10 items-center gap-2 rounded-full bg-primary-50 px-4 text-sm font-semibold text-primary-900"
    >
      <CalendarDays class="size-4" />Per {{ formatDate(todayIso()) }}
    </span>
    <div v-else class="inline-flex h-10 items-center rounded-full bg-primary-900 p-1 text-white">
      <button
        type="button"
        class="press grid size-8 place-items-center rounded-full hover:bg-white/10"
        aria-label="Tahun sebelumnya"
        @click="setYear(year - 1)"
      >
        <ChevronLeft class="size-4" />
      </button>
      <span class="tabular min-w-16 text-center text-sm font-semibold">{{ year }}</span>
      <button
        type="button"
        class="press grid size-8 place-items-center rounded-full hover:bg-white/10"
        aria-label="Tahun berikutnya"
        @click="setYear(year + 1)"
      >
        <ChevronRight class="size-4" />
      </button>
    </div>
  </div>

  <YearlyReport v-if="report.period === 'year'" :year="year" />
  <component :is="COMPONENTS[report.slug as keyof typeof COMPONENTS]" v-else :period="period" />
</template>
