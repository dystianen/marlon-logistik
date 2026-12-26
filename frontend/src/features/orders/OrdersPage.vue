<script setup lang="ts">
import { FileText, Plus, Search, TriangleAlert } from 'lucide-vue-next'
import { computed, ref } from 'vue'
import { useRouter } from 'vue-router'
import type { DoStatus, OrderView } from '@/shared/api/types'
import { formatDate, monthParam } from '@/shared/lib/date'
import { formatRupiah } from '@/shared/lib/rupiah'
import { paymentLabel, paymentTone, statusLabel, statusTone } from '@/shared/lib/status'
import AppButton from '@/shared/ui/AppButton.vue'
import DataTable, { type Column } from '@/shared/ui/DataTable.vue'
import EmptyState from '@/shared/ui/EmptyState.vue'
import { inputClass } from '@/shared/ui/inputClass'
import MonthPicker from '@/shared/ui/MonthPicker.vue'
import PageHeader from '@/shared/ui/PageHeader.vue'
import StatusBadge from '@/shared/ui/StatusBadge.vue'
import { useOrders } from './api'

const router = useRouter()
const month = ref<string | null>(monthParam(new Date()))
const chip = ref<DoStatus | 'all' | 'shortage'>('all')
const q = ref('')

const range = computed(() => {
  if (!month.value) return { from: null, to: null }
  const [y, m] = month.value.split('-').map(Number)
  const last = new Date(y, m, 0).getDate()
  return { from: `${month.value}-01`, to: `${month.value}-${String(last).padStart(2, '0')}` }
})

const { data, isPending } = useOrders(() => ({
  ...range.value,
  status: chip.value === 'all' || chip.value === 'shortage' ? null : chip.value,
  shortage: chip.value === 'shortage' ? true : null,
  q: q.value.trim() || null,
}))

const chips: { value: DoStatus | 'all' | 'shortage'; label: string }[] = [
  { value: 'all', label: 'Semua' },
  { value: 'dibuat', label: 'Dibuat' },
  { value: 'berangkat', label: 'Berangkat' },
  { value: 'diterima', label: 'Diterima' },
  { value: 'lunas', label: 'Lunas' },
  { value: 'batal', label: 'Batal' },
  { value: 'shortage', label: 'Ada selisih' },
]

const columns: Column<OrderView>[] = [
  { key: 'number', label: 'No. DO' },
  { key: 'date', label: 'Tanggal', format: (o) => formatDate(o.date) },
  { key: 'customer', label: 'Customer', format: (o) => o.customer.name },
  { key: 'vehicle', label: 'Truk', format: (o) => o.vehicle.plate },
  { key: 'price', label: 'Harga', align: 'right', format: (o) => formatRupiah(o.price) },
  { key: 'profit', label: 'Laba', align: 'right', format: (o) => formatRupiah(o.profit) },
  { key: 'status', label: 'Status' },
  { key: 'paymentStatus', label: 'Bayar' },
]

const total = computed(() =>
  (data.value ?? []).filter((o) => o.status !== 'batal').reduce((s, o) => s + o.profit, 0),
)
</script>

<template>
  <PageHeader title="DO" subtitle="Delivery order dari dibuat sampai lunas">
    <template #actions>
      <AppButton @click="router.push('/orders/new')"><Plus class="size-4" />DO</AppButton>
    </template>
  </PageHeader>

  <div class="mb-3 flex flex-col gap-3 sm:flex-row sm:items-center">
    <MonthPicker v-model="month" allow-all />
    <div class="relative flex-1">
      <Search
        class="pointer-events-none absolute top-1/2 left-3.5 size-4 -translate-y-1/2 text-muted"
      />
      <input
        v-model="q"
        type="search"
        :class="[inputClass, 'h-10 rounded-full pl-10']"
        placeholder="Cari nomor DO atau customer"
      />
    </div>
  </div>
  <div class="-mx-4 mb-4 flex gap-2 overflow-x-auto px-4 pb-1 sm:mx-0 sm:flex-wrap sm:px-0">
    <button
      v-for="c in chips"
      :key="c.value"
      type="button"
      class="h-9 shrink-0 rounded-full px-4 text-sm font-semibold transition"
      :class="
        chip === c.value
          ? 'bg-primary-900 text-white'
          : 'bg-surface text-ink/70 shadow-[var(--shadow-card)]'
      "
      @click="chip = c.value"
    >
      {{ c.label }}
    </button>
  </div>

  <div v-if="isPending" class="card h-64 animate-pulse" />
  <div v-else-if="!data?.length" class="card">
    <EmptyState
      :icon="FileText"
      title="Belum ada DO"
      text="DO yang cocok dengan filter akan muncul di sini."
    >
      <AppButton @click="router.push('/orders/new')"><Plus class="size-4" />Buat DO</AppButton>
    </EmptyState>
  </div>
  <template v-else>
    <p class="mb-2 text-sm text-muted">
      {{ data.length }} DO · laba
      <span class="tabular font-semibold text-ink">{{ formatRupiah(total) }}</span>
    </p>
    <div class="card overflow-hidden">
      <DataTable
        :columns="columns"
        :rows="data"
        :row-key="(o) => o.id"
        @select="(o) => router.push(`/orders/${o.id}`)"
      >
        <template #cell-number="{ row }">
          <span class="font-semibold">{{ row.number }}</span>
          <TriangleAlert v-if="row.hasShortage" class="ml-1 inline size-3.5 text-danger" />
        </template>
        <template #cell-status="{ row }">
          <StatusBadge :tone="statusTone(row.status)" :label="statusLabel(row.status)" />
        </template>
        <template #cell-paymentStatus="{ row }">
          <StatusBadge
            v-if="row.status !== 'batal'"
            :tone="paymentTone(row.paymentStatus)"
            :label="paymentLabel(row.paymentStatus)"
          />
        </template>
        <template #card="{ row }">
          <RouterLink :to="`/orders/${row.id}`" class="flex items-center gap-3 px-4 py-3.5">
            <div class="min-w-0 flex-1">
              <p class="flex items-center gap-1.5 font-semibold">
                {{ row.number }}
                <TriangleAlert v-if="row.hasShortage" class="size-3.5 text-danger" />
              </p>
              <p class="truncate text-sm text-ink/80">{{ row.customer.name }}</p>
              <p class="text-xs text-muted">{{ formatDate(row.date) }} · {{ row.vehicle.plate }}</p>
            </div>
            <div class="flex flex-col items-end gap-1.5">
              <StatusBadge :tone="statusTone(row.status)" :label="statusLabel(row.status)" />
              <span class="tabular text-sm font-bold">{{ formatRupiah(row.profit) }}</span>
            </div>
          </RouterLink>
        </template>
      </DataTable>
    </div>
  </template>
</template>
