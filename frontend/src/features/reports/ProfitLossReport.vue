<script setup lang="ts">
import type { ProfitLoss } from '@/shared/api/types'
import type { PeriodParams } from '@/shared/lib/date'
import { formatRupiah } from '@/shared/lib/rupiah'
import { useReport } from './api'

const props = defineProps<{ period: PeriodParams }>()
const { data, isPending } = useReport<ProfitLoss>('profit-loss', () => props.period)

const minus = (n: number) => (n ? `−${formatRupiah(n)}` : formatRupiah(0))
</script>

<template>
  <div v-if="isPending" class="card h-80 animate-pulse" />
  <div
    v-else-if="data"
    class="grid grid-cols-1 gap-4 lg:grid-cols-[1fr_18rem] lg:items-start [&>*]:min-w-0"
  >
    <section class="card overflow-hidden">
      <table class="w-full text-[15px]">
        <tbody>
          <tr class="border-b border-line">
            <td class="px-4 py-3 font-semibold">Pendapatan DO</td>
            <td class="tabular px-4 py-3 text-right font-semibold">
              {{ formatRupiah(data.revenue) }}
            </td>
          </tr>
          <tr class="text-ink/80">
            <td class="px-4 pt-3 pb-1 pl-8">Modal berangkat</td>
            <td class="tabular px-4 pt-3 pb-1 text-right">{{ minus(data.doCosts.departure) }}</td>
          </tr>
          <tr class="text-ink/80">
            <td class="px-4 py-1 pl-8">Jasa muat</td>
            <td class="tabular px-4 py-1 text-right">{{ minus(data.doCosts.loading) }}</td>
          </tr>
          <tr class="border-b border-line text-ink/80">
            <td class="px-4 pt-1 pb-3 pl-8">Jasa bongkar</td>
            <td class="tabular px-4 pt-1 pb-3 text-right">{{ minus(data.doCosts.unloading) }}</td>
          </tr>
          <tr class="border-b border-line bg-primary-50/60">
            <td class="px-4 py-3 font-bold">Laba kotor DO</td>
            <td class="tabular px-4 py-3 text-right font-bold">
              {{ formatRupiah(data.grossProfit) }}
            </td>
          </tr>
          <tr class="text-ink/80">
            <td class="px-4 pt-3 pb-1 pl-8">Maintenance</td>
            <td class="tabular px-4 pt-3 pb-1 text-right">{{ minus(data.maintenance) }}</td>
          </tr>
          <tr class="text-ink/80">
            <td class="px-4 py-1 pl-8">Pajak kendaraan</td>
            <td class="tabular px-4 py-1 text-right">{{ minus(data.taxes) }}</td>
          </tr>
          <tr class="border-b-2 border-ink/80 text-ink/80">
            <td class="px-4 pt-1 pb-3 pl-8">Pengeluaran bulanan</td>
            <td class="tabular px-4 pt-1 pb-3 text-right">{{ minus(data.expenses) }}</td>
          </tr>
          <tr>
            <td class="px-4 py-4 text-lg font-bold">Laba bersih</td>
            <td
              class="tabular px-4 py-4 text-right text-lg font-bold"
              :class="data.netProfit < 0 ? 'text-danger' : 'text-primary-900'"
            >
              {{ formatRupiah(data.netProfit) }}
            </td>
          </tr>
        </tbody>
      </table>
    </section>
    <aside class="flex flex-col gap-3">
      <div class="hero p-5">
        <p class="text-xs font-semibold tracking-wider text-white/60 uppercase">Laba bersih</p>
        <p class="tabular mt-1 text-2xl font-bold">{{ formatRupiah(data.netProfit) }}</p>
        <p class="mt-2 text-sm text-white/70">{{ data.orderCount }} DO dalam periode ini</p>
      </div>
      <p
        v-if="data.provisionalCount"
        class="rounded-xl bg-warning-soft px-4 py-3 text-sm text-warning"
      >
        {{ data.provisionalCount }} DO labanya masih sementara (belum ada penerimaan, jasa bongkar
        belum dihitung).
      </p>
    </aside>
  </div>
</template>
