<script setup lang="ts">
import { computed } from 'vue'
import type { ProfitLoss } from '@/shared/api/types'
import type { PeriodParams } from '@/shared/lib/date'
import { marginPercent } from '@/shared/lib/money'
import { formatRupiah } from '@/shared/lib/rupiah'
import { useReport } from './api'

const props = defineProps<{ period: PeriodParams }>()
const { data, isPending } = useReport<ProfitLoss>('profit-loss', () => props.period)
const margin = computed(() =>
  data.value ? marginPercent(data.value.netProfit, data.value.revenue) : null,
)

const minus = (n: number) => (n ? `−${formatRupiah(n)}` : formatRupiah(0))
</script>

<template>
  <div v-if="isPending" class="skeleton h-96 rounded-[var(--radius-card)]" />
  <div
    v-else-if="data"
    class="grid grid-cols-1 gap-4 lg:grid-cols-[1fr_18rem] lg:items-start [&>*]:min-w-0"
  >
    <section class="card reveal overflow-hidden text-[15px]">
      <div class="flex items-center justify-between gap-3 px-4 py-3.5 font-semibold">
        <span>Pendapatan DO</span>
        <span class="tabular whitespace-nowrap">{{ formatRupiah(data.revenue) }}</span>
      </div>
      <div class="border-t border-line px-4 py-2 text-ink/75">
        <div class="flex justify-between gap-3 py-1 pl-3">
          <span>Modal berangkat</span>
          <span class="tabular whitespace-nowrap">{{ minus(data.doCosts.departure) }}</span>
        </div>
        <div class="flex justify-between gap-3 py-1 pl-3">
          <span>Jasa muat</span>
          <span class="tabular whitespace-nowrap">{{ minus(data.doCosts.loading) }}</span>
        </div>
        <div class="flex justify-between gap-3 py-1 pl-3">
          <span>Jasa bongkar</span>
          <span class="tabular whitespace-nowrap">{{ minus(data.doCosts.unloading) }}</span>
        </div>
      </div>
      <div
        class="flex justify-between gap-3 border-t border-line bg-primary-50/70 px-4 py-3 font-bold"
      >
        <span>Laba kotor DO</span>
        <span class="tabular whitespace-nowrap">{{ formatRupiah(data.grossProfit) }}</span>
      </div>
      <div class="border-t border-line px-4 py-2 text-ink/75">
        <div class="flex justify-between gap-3 py-1 pl-3">
          <span>Maintenance</span>
          <span class="tabular whitespace-nowrap">{{ minus(data.maintenance) }}</span>
        </div>
        <div class="flex justify-between gap-3 py-1 pl-3">
          <span>Pajak kendaraan</span>
          <span class="tabular whitespace-nowrap">{{ minus(data.taxes) }}</span>
        </div>
        <div class="flex justify-between gap-3 py-1 pl-3">
          <span>Pengeluaran bulanan</span>
          <span class="tabular whitespace-nowrap">{{ minus(data.expenses) }}</span>
        </div>
        <div v-if="data.trips" class="flex justify-between gap-3 py-1 pl-3">
          <span>Uang jalan operasional</span>
          <span class="tabular whitespace-nowrap">{{ minus(data.trips) }}</span>
        </div>
      </div>
      <div class="flex items-center justify-between gap-3 border-t-2 border-ink/80 px-4 py-4">
        <span class="text-lg font-bold">Laba bersih</span>
        <span
          class="tabular text-lg font-bold whitespace-nowrap"
          :class="data.netProfit < 0 ? 'text-danger' : 'text-accent'"
        >
          {{ formatRupiah(data.netProfit) }}
        </span>
      </div>
    </section>
    <aside class="flex flex-col gap-3">
      <div class="card grid grid-cols-2 gap-3 p-4">
        <div>
          <p class="text-xs text-muted">Jumlah DO</p>
          <p class="tabular text-lg font-bold">{{ data.orderCount }}</p>
        </div>
        <div>
          <p class="text-xs text-muted">Margin</p>
          <p class="tabular text-lg font-bold">{{ margin === null ? '–' : `${margin}%` }}</p>
        </div>
      </div>
      <p
        v-if="data.provisionalCount"
        class="rounded-2xl bg-warning-soft px-4 py-3 text-sm text-warning"
      >
        {{ data.provisionalCount }} DO labanya masih sementara (belum ada penerimaan, jasa bongkar
        belum dihitung).
      </p>
    </aside>
  </div>
</template>
