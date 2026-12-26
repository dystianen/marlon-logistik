<script setup lang="ts">
import type { PeriodParams } from '@/shared/lib/date'
import OrdersReport from './OrdersReport.vue'
import ProfitLossReport from './ProfitLossReport.vue'
import ReceivablesReport from './ReceivablesReport.vue'
import SpendingReport from './SpendingReport.vue'
import VehiclesReport from './VehiclesReport.vue'

/** Every period report, one per printed page (only rendered while printing). */
defineProps<{ period: PeriodParams; label: string }>()

const SECTIONS = [
  { title: 'Laporan Laba Rugi', component: ProfitLossReport },
  { title: 'Laporan per Truk', component: VehiclesReport },
  { title: 'Daftar DO', component: OrdersReport },
  { title: 'Laporan Piutang', component: ReceivablesReport },
  { title: 'Laporan Pengeluaran', component: SpendingReport },
]
</script>

<template>
  <div class="print-only">
    <section v-for="s in SECTIONS" :key="s.title" class="print-section">
      <h2 class="mb-1 text-base font-bold">{{ s.title }}</h2>
      <p class="mb-3 text-xs">
        {{ s.title === 'Laporan Piutang' ? 'Per hari ini' : `Periode: ${label}` }}
      </p>
      <component :is="s.component" :period="period" />
    </section>
  </div>
</template>
