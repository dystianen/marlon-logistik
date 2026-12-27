<script setup lang="ts">
import { useQuery } from '@tanstack/vue-query'
import { computed } from 'vue'
import { Bar } from 'vue-chartjs'
import { api } from '@/shared/api/client'
import type { Yearly } from '@/shared/api/types'
import { barOptionsFor, trendChartData, useChartPalette } from '@/shared/lib/charts'
import { formatRupiah } from '@/shared/lib/rupiah'

const props = defineProps<{ year: number }>()
const { data, isPending } = useQuery({
  queryKey: computed(() => ['reports', 'yearly', props.year]),
  queryFn: () => api<Yearly>('GET', `/reports/yearly?year=${props.year}`),
})
const palette = useChartPalette()
const chart = computed(() => (data.value ? trendChartData(data.value.months, palette.value) : null))
const chartOptions = computed(() => barOptionsFor(palette.value))
const MONTHS = [
  'Januari',
  'Februari',
  'Maret',
  'April',
  'Mei',
  'Juni',
  'Juli',
  'Agustus',
  'September',
  'Oktober',
  'November',
  'Desember',
]
const maxAbs = computed(() =>
  Math.max(1, ...(data.value?.months ?? []).map((m) => Math.abs(m.netProfit))),
)
const cols = ['revenue', 'doCosts', 'maintenance', 'taxes', 'expenses', 'netProfit'] as const
</script>

<template>
  <div v-if="isPending" class="card h-80 animate-pulse" />
  <div v-else-if="data" class="flex flex-col gap-4">
    <div class="grid grid-cols-1 gap-3 sm:grid-cols-3">
      <div class="hero p-5 sm:col-span-1">
        <p class="text-xs font-semibold tracking-wider text-white/60 uppercase">
          Laba bersih {{ data.year }}
        </p>
        <p class="tabular mt-1 text-2xl font-bold">{{ formatRupiah(data.totals.netProfit) }}</p>
      </div>
      <div class="card p-5">
        <p class="text-xs text-muted">Pendapatan</p>
        <p class="tabular text-lg font-bold">{{ formatRupiah(data.totals.revenue) }}</p>
      </div>
      <div class="card p-5">
        <p class="text-xs text-muted">Jumlah DO</p>
        <p class="tabular text-lg font-bold">{{ data.totals.orderCount }}</p>
      </div>
    </div>

    <section v-if="chart" class="card no-print p-4 lg:p-5">
      <h2 class="mb-3 text-sm font-bold">Pendapatan & laba per bulan</h2>
      <div class="h-64"><Bar :data="chart" :options="chartOptions" /></div>
    </section>

    <section class="card overflow-hidden md:hidden print:hidden">
      <ul class="divide-y divide-line/70">
        <li v-for="(m, i) in data.months" :key="m.month" class="px-4 py-3">
          <div class="flex items-baseline justify-between gap-3">
            <span class="font-semibold">{{ MONTHS[i] }}</span>
            <span
              class="tabular font-bold"
              :class="m.netProfit < 0 ? 'text-danger' : m.netProfit === 0 && 'text-muted'"
            >
              {{ formatRupiah(m.netProfit) }}
            </span>
          </div>
          <div class="mt-1.5 h-1.5 overflow-hidden rounded-full bg-bg">
            <div
              class="h-full rounded-full"
              :style="{
                width: `${(Math.abs(m.netProfit) / maxAbs) * 100}%`,
                background:
                  m.netProfit < 0
                    ? palette.loss
                    : `linear-gradient(90deg, ${palette.profit}, ${palette.profitEnd})`,
              }"
            />
          </div>
          <p class="mt-1 text-xs text-muted">
            {{ m.orderCount }} DO · pendapatan {{ formatRupiah(m.revenue) }}
          </p>
        </li>
      </ul>
      <div class="flex justify-between border-t border-line px-4 py-3 font-bold">
        <span>Total</span><span class="tabular">{{ formatRupiah(data.totals.netProfit) }}</span>
      </div>
    </section>

    <section class="card hidden overflow-x-auto md:block print:block">
      <table class="w-full min-w-[46rem] text-sm">
        <thead>
          <tr class="border-b border-line text-left text-xs text-muted">
            <th class="px-4 py-3 font-semibold">Bulan</th>
            <th class="px-3 py-3 text-right font-semibold">DO</th>
            <th class="px-3 py-3 text-right font-semibold">Pendapatan</th>
            <th class="px-3 py-3 text-right font-semibold">Biaya DO</th>
            <th class="px-3 py-3 text-right font-semibold">Maintenance</th>
            <th class="px-3 py-3 text-right font-semibold">Pajak</th>
            <th class="px-3 py-3 text-right font-semibold">Pengeluaran</th>
            <th class="px-4 py-3 text-right font-semibold">Laba bersih</th>
          </tr>
        </thead>
        <tbody class="tabular">
          <tr v-for="(m, i) in data.months" :key="m.month" class="border-b border-line/60">
            <td class="px-4 py-2.5 font-semibold">{{ MONTHS[i] }}</td>
            <td class="px-3 py-2.5 text-right">{{ m.orderCount }}</td>
            <td
              v-for="k in cols"
              :key="k"
              class="px-3 py-2.5 text-right last:px-4"
              :class="k === 'netProfit' && ['font-semibold', m.netProfit < 0 && 'text-danger']"
            >
              {{ formatRupiah(m[k]) }}
            </td>
          </tr>
        </tbody>
        <tfoot class="tabular font-bold">
          <tr>
            <td class="px-4 py-3">Total</td>
            <td class="px-3 py-3 text-right">{{ data.totals.orderCount }}</td>
            <td v-for="k in cols" :key="k" class="px-3 py-3 text-right last:px-4">
              {{ formatRupiah(data.totals[k]) }}
            </td>
          </tr>
        </tfoot>
      </table>
    </section>

    <section class="card overflow-hidden md:hidden print:hidden">
      <h2 class="px-4 pt-4 text-sm font-bold">Per truk {{ data.year }}</h2>
      <ul class="divide-y divide-line/70">
        <li
          v-for="r in data.perVehicle"
          :key="r.vehicleId"
          class="flex items-center gap-3 px-4 py-3"
        >
          <div class="min-w-0 flex-1">
            <p class="truncate font-semibold">{{ r.plate }}</p>
            <p class="text-xs text-muted">{{ r.orderCount }} DO · {{ formatRupiah(r.revenue) }}</p>
          </div>
          <span class="tabular font-bold" :class="r.profit < 0 && 'text-danger'">
            {{ formatRupiah(r.profit) }}
          </span>
        </li>
        <li v-if="!data.perVehicle.length" class="px-4 py-6 text-center text-sm text-muted">
          Belum ada aktivitas truk.
        </li>
      </ul>
    </section>

    <section class="card hidden overflow-x-auto md:block print:block">
      <h2 class="px-4 pt-4 text-sm font-bold">Per truk {{ data.year }}</h2>
      <table class="w-full min-w-[36rem] text-sm">
        <thead>
          <tr class="border-b border-line text-left text-xs text-muted">
            <th class="px-4 py-3 font-semibold">Truk</th>
            <th class="px-3 py-3 text-right font-semibold">DO</th>
            <th class="px-3 py-3 text-right font-semibold">Pendapatan</th>
            <th class="px-3 py-3 text-right font-semibold">Biaya</th>
            <th class="px-4 py-3 text-right font-semibold">Laba</th>
          </tr>
        </thead>
        <tbody class="tabular">
          <tr
            v-for="r in data.perVehicle"
            :key="r.vehicleId"
            class="border-b border-line/60 last:border-0"
          >
            <td class="px-4 py-2.5 font-semibold">{{ r.plate }}</td>
            <td class="px-3 py-2.5 text-right">{{ r.orderCount }}</td>
            <td class="px-3 py-2.5 text-right">{{ formatRupiah(r.revenue) }}</td>
            <td class="px-3 py-2.5 text-right">
              {{ formatRupiah(r.doCosts + r.maintenance + r.taxes + r.expenses) }}
            </td>
            <td class="px-4 py-2.5 text-right font-semibold" :class="r.profit < 0 && 'text-danger'">
              {{ formatRupiah(r.profit) }}
            </td>
          </tr>
          <tr v-if="!data.perVehicle.length">
            <td colspan="5" class="px-4 py-6 text-center text-muted">Belum ada aktivitas truk.</td>
          </tr>
        </tbody>
      </table>
    </section>
  </div>
</template>
