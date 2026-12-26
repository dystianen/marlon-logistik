<script setup lang="ts">
import { computed } from 'vue'
import type { OrderView } from '@/shared/api/types'
import { formatDate, type PeriodParams } from '@/shared/lib/date'
import { formatRupiah } from '@/shared/lib/rupiah'
import { paymentLabel, statusLabel } from '@/shared/lib/status'
import { useReport } from './api'

const props = defineProps<{ period: PeriodParams }>()
const { data, isPending } = useReport<OrderView[]>('orders', () => props.period)
const sum = (f: (o: OrderView) => number) =>
  computed(() => (data.value ?? []).reduce((s, o) => s + f(o), 0))
const price = sum((o) => (o.status === 'batal' ? 0 : o.price))
const costs = sum((o) => o.departureCost + o.loadingFee + o.unloadingFee)
const profit = sum((o) => o.profit)
const paid = sum((o) => o.paid)
</script>

<template>
  <div v-if="isPending" class="card h-64 animate-pulse" />
  <section v-else class="card overflow-x-auto">
    <table class="w-full min-w-[52rem] text-sm">
      <thead>
        <tr class="border-b border-line text-left text-xs text-muted">
          <th class="px-4 py-3 font-semibold">No. DO</th>
          <th class="px-3 py-3 font-semibold">Tanggal</th>
          <th class="px-3 py-3 font-semibold">Truk</th>
          <th class="px-3 py-3 font-semibold">Customer</th>
          <th class="px-3 py-3 text-right font-semibold">Harga</th>
          <th class="px-3 py-3 text-right font-semibold">Biaya</th>
          <th class="px-3 py-3 text-right font-semibold">Laba</th>
          <th class="px-3 py-3 font-semibold">Status</th>
          <th class="px-4 py-3 text-right font-semibold">Dibayar</th>
        </tr>
      </thead>
      <tbody>
        <tr
          v-for="o in data"
          :key="o.id"
          class="border-b border-line/60"
          :class="o.status === 'batal' && 'text-muted'"
        >
          <td class="px-4 py-2.5 font-semibold">
            <RouterLink :to="`/orders/${o.id}`">{{ o.number }}</RouterLink>
          </td>
          <td class="px-3 py-2.5 whitespace-nowrap">{{ formatDate(o.date) }}</td>
          <td class="px-3 py-2.5 whitespace-nowrap">{{ o.vehicle.plate }}</td>
          <td class="px-3 py-2.5">{{ o.customer.name }}</td>
          <td
            class="tabular px-3 py-2.5 text-right"
            :class="o.status === 'batal' && 'line-through'"
          >
            {{ formatRupiah(o.price) }}
          </td>
          <td class="tabular px-3 py-2.5 text-right">
            {{ formatRupiah(o.departureCost + o.loadingFee + o.unloadingFee) }}
          </td>
          <td class="tabular px-3 py-2.5 text-right font-semibold">
            {{ formatRupiah(o.profit) }}<span v-if="!o.profitFinal && o.status !== 'batal'">*</span>
          </td>
          <td class="px-3 py-2.5 whitespace-nowrap">
            {{ statusLabel(o.status) }}
            <span v-if="o.status !== 'batal'" class="text-xs text-muted"
              >· {{ paymentLabel(o.paymentStatus) }}</span
            >
          </td>
          <td class="tabular px-4 py-2.5 text-right">{{ formatRupiah(o.paid) }}</td>
        </tr>
        <tr v-if="!data?.length">
          <td colspan="9" class="px-4 py-8 text-center text-muted">Tidak ada DO di periode ini.</td>
        </tr>
      </tbody>
      <tfoot v-if="data?.length" class="tabular font-bold">
        <tr>
          <td class="px-4 py-3" colspan="4">Total ({{ data.length }} DO)</td>
          <td class="px-3 py-3 text-right">{{ formatRupiah(price) }}</td>
          <td class="px-3 py-3 text-right">{{ formatRupiah(costs) }}</td>
          <td class="px-3 py-3 text-right">{{ formatRupiah(profit) }}</td>
          <td />
          <td class="px-4 py-3 text-right">{{ formatRupiah(paid) }}</td>
        </tr>
      </tfoot>
    </table>
    <p class="px-4 pb-3 text-xs text-muted">* laba sementara, jasa bongkar belum dicatat.</p>
  </section>
</template>
