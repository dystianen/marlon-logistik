<script setup lang="ts">
import { computed } from 'vue'
import { Doughnut } from 'vue-chartjs'
import {
  type CostBreakdown,
  costChartData,
  doughnutOptions,
  useChartPalette,
} from '@/shared/lib/charts'
import { formatRupiah, formatRupiahShort } from '@/shared/lib/rupiah'

const props = defineProps<{ breakdown: CostBreakdown; revenue: number; profit: number }>()
const palette = useChartPalette()
const data = computed(() => costChartData(props.breakdown, palette.value))
const total = computed(() => Object.values(props.breakdown).reduce((s, v) => s + v, 0))
</script>

<template>
  <p v-if="!data" class="py-8 text-center text-sm text-muted">Belum ada biaya bulan ini.</p>
  <div v-else class="flex flex-col items-center gap-4 sm:flex-row">
    <div class="relative size-40 shrink-0 sm:size-32">
      <Doughnut :data="data" :options="doughnutOptions" />
      <div class="pointer-events-none absolute inset-0 grid place-items-center text-center">
        <div>
          <p class="text-[10px] text-muted">Total</p>
          <p class="tabular text-sm font-bold">{{ formatRupiahShort(total) }}</p>
        </div>
      </div>
    </div>
    <ul class="flex w-full min-w-0 flex-1 flex-col gap-1.5 text-xs">
      <li v-for="(label, i) in data.labels" :key="label" class="flex items-center gap-2">
        <span
          class="size-2.5 shrink-0 rounded-sm"
          :style="{ background: data.datasets[0].backgroundColor[i] }"
        />
        <span class="flex-1 truncate text-ink/80">{{ label }}</span>
        <span class="tabular font-semibold">{{ formatRupiah(data.datasets[0].data[i]) }}</span>
      </li>
    </ul>
  </div>
  <!-- Profit = revenue − every cost above; the same figure as the profit card. -->
  <dl class="mt-4 grid grid-cols-3 gap-2 border-t border-line pt-3 text-xs">
    <div>
      <dt class="text-muted">Pendapatan</dt>
      <dd class="tabular mt-0.5 text-sm font-semibold">{{ formatRupiahShort(revenue) }}</dd>
    </div>
    <div>
      <dt class="text-muted">Total biaya</dt>
      <dd class="tabular mt-0.5 text-sm font-semibold">−{{ formatRupiahShort(total) }}</dd>
    </div>
    <div class="text-right">
      <dt class="text-muted">Laba</dt>
      <dd
        class="tabular mt-0.5 text-sm font-bold"
        :class="profit < 0 ? 'text-danger' : 'text-success'"
        :title="formatRupiah(profit)"
      >
        {{ formatRupiahShort(profit) }}
      </dd>
    </div>
  </dl>
</template>
