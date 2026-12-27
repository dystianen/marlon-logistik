<script setup lang="ts">
import { computed } from 'vue'
import { useChartPalette } from '@/shared/lib/charts'
import { formatRupiahShort } from '@/shared/lib/rupiah'

const props = defineProps<{ rows: { vehicleId: number; plate: string; profit: number }[] }>()
const palette = useChartPalette()
const max = computed(() => Math.max(1, ...props.rows.map((r) => Math.abs(r.profit))))
</script>

<template>
  <p v-if="!rows.length" class="py-10 text-center text-sm text-muted">
    Belum ada aktivitas kendaraan bulan ini.
  </p>
  <ul v-else class="flex flex-col gap-3">
    <li v-for="(r, i) in rows" :key="r.vehicleId">
      <RouterLink :to="`/vehicles/${r.vehicleId}`" class="block">
        <div class="mb-1 flex justify-between text-xs">
          <span class="font-semibold">{{ r.plate }}</span>
          <span class="tabular font-semibold" :class="r.profit < 0 && 'text-danger'">
            {{ formatRupiahShort(r.profit) }}
          </span>
        </div>
        <div class="h-2 overflow-hidden rounded-full bg-bg">
          <div
            class="h-full rounded-full"
            :style="{
              width: `${Math.max(4, (Math.abs(r.profit) / max) * 100)}%`,
              background: r.profit < 0 ? palette.loss : palette.series[i % palette.series.length],
            }"
          />
        </div>
      </RouterLink>
    </li>
  </ul>
</template>
