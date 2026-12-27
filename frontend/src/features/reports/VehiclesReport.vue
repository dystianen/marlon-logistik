<script setup lang="ts">
import { computed } from 'vue'
import type { VehicleRow } from '@/shared/api/types'
import type { PeriodParams } from '@/shared/lib/date'
import { formatRupiah, formatRupiahShort } from '@/shared/lib/rupiah'
import { useReport } from './api'

const props = defineProps<{ period: PeriodParams }>()
const { data, isPending } = useReport<VehicleRow[]>('vehicles', () => props.period)
const keys = ['revenue', 'doCosts', 'maintenance', 'taxes', 'expenses', 'profit'] as const
const maxAbs = computed(() => Math.max(1, ...(data.value ?? []).map((r) => Math.abs(r.profit))))
const totals = computed(() =>
  Object.fromEntries(keys.map((k) => [k, (data.value ?? []).reduce((s, r) => s + r[k], 0)])),
)
</script>

<template>
  <div v-if="isPending" class="card h-64 animate-pulse" />
  <template v-else>
    <div class="flex flex-col gap-3 md:hidden print:hidden">
      <p v-if="!data?.length" class="card px-4 py-8 text-center text-sm text-muted">
        Tidak ada aktivitas truk di periode ini.
      </p>
      <details v-for="r in data" :key="r.vehicleId" class="card group overflow-hidden">
        <summary class="flex cursor-pointer list-none items-center gap-3 px-4 py-3.5">
          <div class="min-w-0 flex-1">
            <p class="flex items-baseline gap-2">
              <span class="truncate font-semibold">{{ r.plate }}</span>
              <span class="shrink-0 text-xs text-muted">{{
                r.category === 'operasional' ? 'Operasional' : `${r.orderCount} DO`
              }}</span>
            </p>
            <div class="mt-2 h-2 overflow-hidden rounded-full bg-bg">
              <div
                class="h-full rounded-full"
                :class="r.profit < 0 ? 'bg-danger' : 'bg-primary-700'"
                :style="{ width: `${Math.max(4, (Math.abs(r.profit) / maxAbs) * 100)}%` }"
              />
            </div>
          </div>
          <span class="tabular shrink-0 font-bold" :class="r.profit < 0 && 'text-danger'">
            {{ formatRupiahShort(r.profit) }}
          </span>
        </summary>
        <dl class="grid grid-cols-2 gap-y-1.5 border-t border-line px-4 py-3 text-sm">
          <dt class="text-muted">Pendapatan</dt>
          <dd class="tabular text-right">{{ formatRupiah(r.revenue) }}</dd>
          <dt class="text-muted">Biaya DO</dt>
          <dd class="tabular text-right">−{{ formatRupiah(r.doCosts) }}</dd>
          <dt class="text-muted">Maintenance</dt>
          <dd class="tabular text-right">−{{ formatRupiah(r.maintenance) }}</dd>
          <dt class="text-muted">Pajak</dt>
          <dd class="tabular text-right">−{{ formatRupiah(r.taxes) }}</dd>
          <dt class="text-muted">Pengeluaran</dt>
          <dd class="tabular text-right">−{{ formatRupiah(r.expenses) }}</dd>
          <dt class="font-semibold">Laba</dt>
          <dd class="tabular text-right font-bold">{{ formatRupiah(r.profit) }}</dd>
        </dl>
      </details>
      <div v-if="data?.length" class="card flex items-center justify-between px-4 py-3">
        <span class="font-semibold">Total laba</span>
        <span class="tabular font-bold">{{ formatRupiah(totals.profit) }}</span>
      </div>
      <p class="px-1 text-xs text-muted">
        Pengeluaran bulanan yang tidak terkait truk tidak masuk ke laba per truk.
      </p>
    </div>
    <section class="card hidden overflow-x-auto md:block print:block">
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
              <span
                v-if="r.category === 'operasional'"
                class="ml-1.5 text-xs font-normal text-muted"
                >(operasional)</span
              >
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
</template>
