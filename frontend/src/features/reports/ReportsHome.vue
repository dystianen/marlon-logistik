<script setup lang="ts">
import { ChevronRight } from 'lucide-vue-next'
import { computed, nextTick, onBeforeUnmount, ref } from 'vue'
import type { ProfitLoss, Receivables, Spending, VehicleRow } from '@/shared/api/types'
import { periodQuery } from '@/shared/lib/date'
import { marginPercent } from '@/shared/lib/money'
import { formatRupiah, formatRupiahShort } from '@/shared/lib/rupiah'
import PageHeader from '@/shared/ui/PageHeader.vue'
import { useReport } from './api'
import DownloadSheet from './DownloadSheet.vue'
import PrintAllReports from './PrintAllReports.vue'
import PrintHeader from './PrintHeader.vue'
import { REPORTS, type ReportDef } from './registry'
import ReportPeriodButton from './ReportPeriodButton.vue'
import { useReportPeriod } from './useReportPeriod'

const { period, query, label, year } = useReportPeriod()
const { data: pl, isPending } = useReport<ProfitLoss>('profit-loss', period)
const { data: trucks } = useReport<VehicleRow[]>('vehicles', period)
const { data: receivables } = useReport<Receivables>('receivables', {})
const { data: spending } = useReport<Spending>('spending', period)

const margin = computed(() =>
  pl.value ? marginPercent(pl.value.netProfit, pl.value.revenue) : null,
)
const costs = computed(() => (pl.value ? pl.value.revenue - pl.value.netProfit : 0))
const spendingTotal = computed(() => {
  const s = spending.value
  return s ? s.maintenance.total + s.taxes.total + s.expenses.total : 0
})

/** Mounts every report, waits until none is still loading, then opens the print dialog. */
const printing = ref(false)
const bundle = ref<HTMLElement | null>(null)
async function printAll() {
  printing.value = true
  await nextTick()
  const loading = () => bundle.value?.querySelector('.skeleton, .animate-pulse') != null
  for (let i = 0; i < 80 && loading(); i++) await new Promise((r) => setTimeout(r, 100))
  await new Promise((r) => setTimeout(r, 150))
  window.print()
}
const done = () => (printing.value = false)
window.addEventListener('afterprint', done)
onBeforeUnmount(() => window.removeEventListener('afterprint', done))

function stat(r: ReportDef): string {
  switch (r.slug) {
    case 'laba-rugi':
      return margin.value === null ? 'Rincian pendapatan & biaya' : `Margin ${margin.value}%`
    case 'per-truk':
      return `${trucks.value?.length ?? 0} truk`
    case 'daftar-do':
      return `${pl.value?.orderCount ?? 0} DO`
    case 'piutang':
      return formatRupiahShort(receivables.value?.total ?? 0)
    case 'pengeluaran':
      return formatRupiahShort(spendingTotal.value)
    default:
      return String(year.value)
  }
}
</script>

<template>
  <PageHeader title="Laporan" class="no-print">
    <template #actions>
      <DownloadSheet :report="null" :query="periodQuery(period)" print-all @print-all="printAll" />
    </template>
  </PageHeader>
  <PrintHeader title="Ringkasan Laporan" :period="label" />

  <div class="no-print mb-4"><ReportPeriodButton /></div>

  <div v-if="isPending" class="skeleton h-44 rounded-[var(--radius-card)]" />
  <section v-else-if="pl" class="hero reveal p-5 lg:p-7">
    <p class="text-xs font-semibold tracking-wider text-white/65 uppercase">
      Laba bersih · {{ label }}
    </p>
    <p class="tabular mt-1 text-[30px] leading-tight font-bold lg:text-4xl">
      {{ formatRupiah(pl.netProfit) }}
    </p>
    <div class="mt-4 grid grid-cols-3 gap-2">
      <div class="rounded-2xl bg-white/10 px-3 py-2.5">
        <p class="text-[11px] text-white/65">Pendapatan</p>
        <p class="tabular text-sm font-semibold">{{ formatRupiahShort(pl.revenue) }}</p>
      </div>
      <div class="rounded-2xl bg-white/10 px-3 py-2.5">
        <p class="text-[11px] text-white/65">Biaya</p>
        <p class="tabular text-sm font-semibold">{{ formatRupiahShort(costs) }}</p>
      </div>
      <div class="rounded-2xl bg-white/10 px-3 py-2.5">
        <p class="text-[11px] text-white/65">Margin</p>
        <p class="tabular text-sm font-semibold">{{ margin === null ? '–' : `${margin}%` }}</p>
      </div>
    </div>
  </section>

  <ul class="stagger no-print mt-4 grid grid-cols-2 gap-3 lg:grid-cols-3">
    <li v-for="r in REPORTS" :key="r.slug" class="min-w-0">
      <RouterLink
        :to="{ path: `/reports/${r.slug}`, query }"
        class="card press flex h-full flex-col gap-3 p-4 transition hover:border-primary-200"
      >
        <div class="flex items-start justify-between">
          <span class="grid size-10 place-items-center rounded-xl bg-primary-50 text-primary-800">
            <component :is="r.icon" class="size-5" />
          </span>
          <ChevronRight class="size-4 text-muted" />
        </div>
        <div class="min-w-0">
          <p class="font-semibold">{{ r.title }}</p>
          <p class="tabular truncate text-sm text-muted">{{ stat(r) }}</p>
        </div>
      </RouterLink>
    </li>
  </ul>

  <div v-if="printing" ref="bundle">
    <PrintAllReports :period="period" :label="label" />
  </div>
</template>
