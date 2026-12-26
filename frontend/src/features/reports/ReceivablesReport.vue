<script setup lang="ts">
import type { Receivables } from '@/shared/api/types'
import { formatDate } from '@/shared/lib/date'
import { formatRupiah } from '@/shared/lib/rupiah'
import { useReport } from './api'

defineProps<{ period?: unknown }>()

const { data, isPending } = useReport<Receivables>('receivables', {})
</script>

<template>
  <div v-if="isPending" class="card h-64 animate-pulse" />
  <section v-else-if="data" class="card overflow-x-auto">
    <table class="w-full min-w-[40rem] text-sm">
      <thead>
        <tr class="border-b border-line text-left text-xs text-muted">
          <th class="px-4 py-3 font-semibold">Customer</th>
          <th class="px-3 py-3 font-semibold">No. DO</th>
          <th class="px-3 py-3 font-semibold">Diterima</th>
          <th class="px-3 py-3 text-right font-semibold">Harga</th>
          <th class="px-3 py-3 text-right font-semibold">Dibayar</th>
          <th class="px-3 py-3 text-right font-semibold">Sisa</th>
          <th class="px-4 py-3 text-right font-semibold">Umur</th>
        </tr>
      </thead>
      <tbody class="tabular">
        <template v-for="c in data.customers" :key="c.customerId">
          <tr v-for="(o, i) in c.orders" :key="o.orderId" class="border-b border-line/60">
            <td class="px-4 py-2.5 font-semibold">{{ i === 0 ? c.name : '' }}</td>
            <td class="px-3 py-2.5">
              <RouterLink :to="`/orders/${o.orderId}`">{{ o.number }}</RouterLink>
            </td>
            <td class="px-3 py-2.5 whitespace-nowrap">{{ formatDate(o.receiptDate) }}</td>
            <td class="px-3 py-2.5 text-right">{{ formatRupiah(o.price) }}</td>
            <td class="px-3 py-2.5 text-right">{{ formatRupiah(o.paid) }}</td>
            <td class="px-3 py-2.5 text-right font-semibold">{{ formatRupiah(o.outstanding) }}</td>
            <td class="px-4 py-2.5 text-right">{{ o.ageDays }} hari</td>
          </tr>
        </template>
        <tr v-if="!data.customers.length">
          <td colspan="7" class="px-4 py-8 text-center text-muted">Tidak ada piutang.</td>
        </tr>
      </tbody>
      <tfoot class="tabular font-bold">
        <tr>
          <td class="px-4 py-3" colspan="5">Total piutang</td>
          <td class="px-3 py-3 text-right">{{ formatRupiah(data.total) }}</td>
          <td />
        </tr>
      </tfoot>
    </table>
  </section>
</template>
