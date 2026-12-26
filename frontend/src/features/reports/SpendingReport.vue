<script setup lang="ts">
import { computed } from 'vue'
import type { Spending } from '@/shared/api/types'
import { formatDate, type PeriodParams } from '@/shared/lib/date'
import { formatRupiah } from '@/shared/lib/rupiah'
import { taxKindLabel } from '@/shared/lib/status'
import { useReport } from './api'

const props = defineProps<{ period: PeriodParams }>()
const { data, isPending } = useReport<Spending>('spending', () => props.period)

interface Row {
  date: string
  text: string
  plate: string | null
  amount: number
}
const groups = computed(() => {
  const s = data.value
  if (!s) return []
  const out: { name: string; total: number; rows: Row[] }[] = [
    {
      name: 'Maintenance',
      total: s.maintenance.total,
      rows: s.maintenance.items.map((m) => ({
        date: m.date,
        text: m.description,
        plate: m.plate,
        amount: m.cost,
      })),
    },
    {
      name: 'Pajak kendaraan',
      total: s.taxes.total,
      rows: s.taxes.items.map((t) => ({
        date: t.paidDate,
        text: `${taxKindLabel(t.kind)} · jatuh tempo ${formatDate(t.dueDate)}`,
        plate: t.plate,
        amount: t.cost,
      })),
    },
    ...s.expenses.byCategory.map((g) => ({
      name: g.name,
      total: g.total,
      rows: g.items.map((e) => ({
        date: e.date,
        text: e.description ?? g.name,
        plate: e.plate,
        amount: e.amount,
      })),
    })),
  ]
  return out.filter((g) => g.rows.length)
})
const total = computed(() => groups.value.reduce((s, g) => s + g.total, 0))
</script>

<template>
  <div v-if="isPending" class="card h-64 animate-pulse" />
  <div v-else class="flex flex-col gap-4">
    <div class="hero flex items-center justify-between p-5">
      <p class="text-sm font-semibold text-white/75">Total pengeluaran</p>
      <p class="tabular text-2xl font-bold">{{ formatRupiah(total) }}</p>
    </div>
    <p v-if="!groups.length" class="card px-4 py-8 text-center text-sm text-muted">
      Tidak ada pengeluaran di periode ini.
    </p>
    <section v-for="g in groups" :key="g.name" class="card overflow-hidden">
      <div class="flex items-center justify-between border-b border-line px-4 py-3">
        <p class="font-bold">{{ g.name }}</p>
        <p class="tabular font-bold">{{ formatRupiah(g.total) }}</p>
      </div>
      <table class="w-full text-sm">
        <tbody>
          <tr v-for="(r, i) in g.rows" :key="i" class="border-b border-line/60 last:border-0">
            <td class="w-28 px-4 py-2.5 whitespace-nowrap text-muted">{{ formatDate(r.date) }}</td>
            <td class="px-3 py-2.5">
              {{ r.text }}<span v-if="r.plate" class="text-muted"> · {{ r.plate }}</span>
            </td>
            <td class="tabular px-4 py-2.5 text-right">{{ formatRupiah(r.amount) }}</td>
          </tr>
        </tbody>
      </table>
    </section>
  </div>
</template>
