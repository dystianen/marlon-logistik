<script setup lang="ts">
import { ChevronDown, FileSpreadsheet, Printer } from 'lucide-vue-next'
import { computed, ref } from 'vue'
import {
  exportUrl,
  formatDate,
  monthParam,
  type PeriodParams,
  periodLabel,
  todayIso,
} from '@/shared/lib/date'
import AppButton from '@/shared/ui/AppButton.vue'
import PageHeader from '@/shared/ui/PageHeader.vue'
import OrdersReport from './OrdersReport.vue'
import PeriodPicker from './PeriodPicker.vue'
import PrintHeader from './PrintHeader.vue'
import ProfitLossReport from './ProfitLossReport.vue'
import ReceivablesReport from './ReceivablesReport.vue'
import SpendingReport from './SpendingReport.vue'
import VehiclesReport from './VehiclesReport.vue'
import YearlyReport from './YearlyReport.vue'

const TABS = [
  {
    key: 'profit-loss',
    label: 'Laba Rugi',
    title: 'Laporan Laba Rugi',
    component: ProfitLossReport,
  },
  { key: 'vehicles', label: 'Per Truk', title: 'Laporan per Truk', component: VehiclesReport },
  { key: 'orders', label: 'Daftar DO', title: 'Daftar DO', component: OrdersReport },
  { key: 'receivables', label: 'Piutang', title: 'Laporan Piutang', component: ReceivablesReport },
  {
    key: 'spending',
    label: 'Pengeluaran',
    title: 'Laporan Pengeluaran',
    component: SpendingReport,
  },
  { key: 'yearly', label: 'Tahunan', title: 'Laporan Tahunan', component: YearlyReport },
] as const

const tab = ref<(typeof TABS)[number]['key']>('profit-loss')
const period = ref<PeriodParams>({ month: monthParam(new Date()) })
const current = computed(() => TABS.find((t) => t.key === tab.value) ?? TABS[0])
const excelOpen = ref(false)
const year = ref(new Date().getFullYear())

const printPeriod = computed(() =>
  tab.value === 'receivables'
    ? `per ${formatDate(todayIso())}`
    : tab.value === 'yearly'
      ? `Januari – Desember ${year.value}`
      : periodLabel(period.value),
)
function printPage() {
  excelOpen.value = false
  window.print()
}
function download(report: string) {
  excelOpen.value = false
  window.location.href =
    report === 'yearly'
      ? `/api/reports/export.xlsx?report=yearly&year=${year.value}`
      : exportUrl(report, period.value)
}
</script>

<template>
  <PageHeader title="Laporan" class="no-print">
    <template #actions>
      <AppButton variant="secondary" size="sm" @click="printPage">
        <Printer class="size-4" /><span class="hidden sm:inline">Print / PDF</span>
      </AppButton>
      <div class="relative">
        <AppButton size="sm" @click="excelOpen = !excelOpen">
          <FileSpreadsheet class="size-4" /><span class="hidden sm:inline">Excel</span>
          <ChevronDown class="size-3.5" />
        </AppButton>
        <div
          v-if="excelOpen"
          class="absolute right-0 z-20 mt-2 w-52 overflow-hidden rounded-xl border border-line bg-surface shadow-[var(--shadow-float)]"
        >
          <button
            type="button"
            class="block w-full px-4 py-3 text-left text-sm font-semibold hover:bg-primary-50"
            @click="download(tab)"
          >
            Laporan ini
          </button>
          <button
            type="button"
            class="block w-full px-4 py-3 text-left text-sm font-semibold hover:bg-primary-50"
            @click="download('all')"
          >
            Semua laporan
          </button>
        </div>
      </div>
    </template>
  </PageHeader>

  <div class="no-print mb-4 flex flex-col gap-3">
    <div class="-mx-4 flex gap-2 overflow-x-auto px-4 pb-1 sm:mx-0 sm:px-0">
      <button
        v-for="t in TABS"
        :key="t.key"
        type="button"
        class="h-9 shrink-0 rounded-full px-4 text-sm font-semibold transition"
        :class="
          tab === t.key
            ? 'bg-primary-900 text-white'
            : 'bg-surface text-ink/70 shadow-[var(--shadow-card)]'
        "
        @click="tab = t.key"
      >
        {{ t.label }}
      </button>
    </div>
    <PeriodPicker v-if="tab !== 'receivables' && tab !== 'yearly'" v-model="period" />
    <div
      v-if="tab === 'yearly'"
      class="inline-flex h-10 items-center self-start rounded-full bg-surface p-1 shadow-[var(--shadow-card)]"
    >
      <button
        type="button"
        class="grid size-8 place-items-center rounded-full text-muted hover:bg-bg"
        aria-label="Tahun sebelumnya"
        @click="year--"
      >
        ‹
      </button>
      <span class="tabular min-w-16 text-center text-sm font-semibold">{{ year }}</span>
      <button
        type="button"
        class="grid size-8 place-items-center rounded-full text-muted hover:bg-bg"
        aria-label="Tahun berikutnya"
        @click="year++"
      >
        ›
      </button>
    </div>
  </div>

  <PrintHeader
    :title="tab === 'yearly' ? `Laporan Tahunan ${year}` : current.title"
    :period="printPeriod"
  />
  <YearlyReport v-if="tab === 'yearly'" :year="year" />
  <component :is="current.component" v-else :period="period" />
</template>
