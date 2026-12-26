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
] as const

const tab = ref<(typeof TABS)[number]['key']>('profit-loss')
const period = ref<PeriodParams>({ month: monthParam(new Date()) })
const current = computed(() => TABS.find((t) => t.key === tab.value) ?? TABS[0])
const excelOpen = ref(false)

const printPeriod = computed(() =>
  tab.value === 'receivables' ? `per ${formatDate(todayIso())}` : periodLabel(period.value),
)
function printPage() {
  excelOpen.value = false
  window.print()
}
function download(report: string) {
  excelOpen.value = false
  window.location.href = exportUrl(report, period.value)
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
    <PeriodPicker v-if="tab !== 'receivables'" v-model="period" />
  </div>

  <PrintHeader :title="current.title" :period="printPeriod" />
  <component :is="current.component" :period="period" />
</template>
