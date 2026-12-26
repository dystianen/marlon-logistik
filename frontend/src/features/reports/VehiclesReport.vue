<script setup lang="ts">
import { computed } from 'vue'
import type { VehicleRow } from '@/shared/api/types'
import type { PeriodParams } from '@/shared/lib/date'
import { formatRupiah } from '@/shared/lib/rupiah'
import { useReport } from './api'

const props = defineProps<{ period: PeriodParams }>()
const { data, isPending } = useReport<VehicleRow[]>('vehicles', () => props.period)
const keys = ['revenue', 'doCosts', 'maintenance', 'taxes', 'expenses', 'profit'] as const
const totals = computed(() =>
  Object.fromEntries(keys.map((k) => [k, (data.value ?? []).reduce((s, r) => s + r[k], 0)])),
)
</script>

<template>
  <div v-if="isPending" class="card h-64 animate-pulse" />
  <section v-else class="card overflow-x-auto">
    <table class="w-full min-w-[44rem] text-sm">
      <thead>
        <tr class="border-b border-line text-left text-xs text-muted">
          <th class="px-4 py-3 font-semibold">Truk</th>
          <th class="px-3 py-3 text-right font-semibold">DO</th>
          <th class="px-3 py-3 text-right font-semibold">Pendapatan</th>
          <th class="px-3 py-3 text-right font-semibold">Biaya DO</th>
          <th class="px-3 py-3 text-right font-semibold">Maintenance</th>
          <th class="px-3 py-3 text-right font-semibold">Pajak</th>
          <th class="px-3 py-3 text-right font-semibold">Pengeluaran</th>
          <th class="px-4 py-3 text-right font-semibold">Laba</th>
        </tr>
      </thead>
      <tbody class="tabular">
        <tr v-for="r in data" :key="r.vehicleId" class="border-b border-line/60">
          <td class="px-4 py-3 font-semibold">
            <RouterLink :to="`/vehicles/${r.vehicleId}`">{{ r.plate }}</RouterLink>
          </td>
          <td class="px-3 py-3 text-right">{{ r.orderCount }}</td>
          <td class="px-3 py-3 text-right">{{ formatRupiah(r.revenue) }}</td>
          <td class="px-3 py-3 text-right">{{ formatRupiah(r.doCosts) }}</td>
          <td class="px-3 py-3 text-right">{{ formatRupiah(r.maintenance) }}</td>
          <td class="px-3 py-3 text-right">{{ formatRupiah(r.taxes) }}</td>
          <td class="px-3 py-3 text-right">{{ formatRupiah(r.expenses) }}</td>
          <td class="px-4 py-3 text-right font-bold" :class="r.profit < 0 && 'text-danger'">
            {{ formatRupiah(r.profit) }}
          </td>
        </tr>
        <tr v-if="!data?.length">
          <td colspan="8" class="px-4 py-8 text-center text-muted">
            Tidak ada aktivitas truk di periode ini.
          </td>
        </tr>
      </tbody>
      <tfoot v-if="data?.length" class="tabular font-bold">
        <tr>
          <td class="px-4 py-3">Total</td>
          <td />
          <td v-for="k in keys" :key="k" class="px-3 py-3 text-right last:px-4">
            {{ formatRupiah(totals[k]) }}
          </td>
        </tr>
      </tfoot>
    </table>
    <p class="px-4 pb-3 text-xs text-muted">
      Pengeluaran bulanan yang tidak terkait truk tidak masuk ke laba per truk.
    </p>
  </section>
</template>
