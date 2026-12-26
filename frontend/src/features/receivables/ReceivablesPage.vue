<script setup lang="ts">
import { useQuery } from '@tanstack/vue-query'
import { HandCoins } from 'lucide-vue-next'
import { api } from '@/shared/api/client'
import type { Receivables } from '@/shared/api/types'
import { formatDate } from '@/shared/lib/date'
import { formatRupiah } from '@/shared/lib/rupiah'
import EmptyState from '@/shared/ui/EmptyState.vue'
import PageHeader from '@/shared/ui/PageHeader.vue'

const { data, isPending } = useQuery({
  queryKey: ['receivables'],
  queryFn: () => api<Receivables>('GET', '/receivables'),
})

const ageTone = (days: number) =>
  days > 60 ? 'text-danger' : days > 30 ? 'text-warning' : 'text-muted'
</script>

<template>
  <PageHeader title="Piutang" subtitle="DO yang barangnya sudah sampai tapi belum lunas" />
  <div v-if="isPending" class="hero h-28 animate-pulse" />
  <template v-else-if="data">
    <div class="hero mb-4 p-5">
      <p class="text-xs font-semibold tracking-wider text-white/60 uppercase">Total piutang</p>
      <p class="tabular text-3xl font-bold">{{ formatRupiah(data.total) }}</p>
      <p class="mt-1 text-sm text-white/70">{{ data.customers.length }} customer</p>
    </div>
    <div v-if="!data.customers.length" class="card">
      <EmptyState
        :icon="HandCoins"
        title="Tidak ada piutang"
        text="Semua DO yang sudah diterima sudah lunas."
      />
    </div>
    <div class="stagger grid grid-cols-1 gap-4 lg:grid-cols-2 [&>*]:min-w-0">
      <section v-for="c in data.customers" :key="c.customerId" class="card overflow-hidden">
        <div class="flex items-center justify-between border-b border-line px-4 py-3">
          <p class="font-bold">{{ c.name }}</p>
          <p class="tabular font-bold text-warning">{{ formatRupiah(c.total) }}</p>
        </div>
        <ul class="divide-y divide-line/70">
          <li v-for="o in c.orders" :key="o.orderId">
            <RouterLink :to="`/orders/${o.orderId}`" class="flex items-center gap-3 px-4 py-3">
              <div class="min-w-0 flex-1">
                <p class="font-semibold">{{ o.number }}</p>
                <p class="text-xs text-muted">
                  Diterima {{ formatDate(o.receiptDate) }} ·
                  <span :class="ageTone(o.ageDays)" class="font-semibold"
                    >{{ o.ageDays }} hari</span
                  >
                </p>
              </div>
              <div class="text-right">
                <p class="tabular font-semibold">{{ formatRupiah(o.outstanding) }}</p>
                <p class="tabular text-xs text-muted">dari {{ formatRupiah(o.price) }}</p>
              </div>
            </RouterLink>
          </li>
        </ul>
      </section>
    </div>
  </template>
</template>
