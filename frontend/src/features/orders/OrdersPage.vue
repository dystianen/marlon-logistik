<script setup lang="ts">
import { FileText, Plus, TriangleAlert } from 'lucide-vue-next'
import { computed, onBeforeUnmount, ref, watch } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { useCustomers } from '@/features/customers/api'
import { useVehicles } from '@/features/vehicles/api'
import { api, withQuery } from '@/shared/api/client'
import type { DoStatus, OrderView } from '@/shared/api/types'
import { formatDate, monthParam, periodLabel } from '@/shared/lib/date'
import {
  activeOrderFilters,
  type OrderFilterKey,
  type OrderFilterState,
  orderApiParams,
  orderQuery,
  parseOrderQuery,
} from '@/shared/lib/filters'
import { formatRupiah } from '@/shared/lib/rupiah'
import { paymentLabel, paymentTone, statusLabel, statusTone } from '@/shared/lib/status'
import { useInfiniteList } from '@/shared/lib/useInfiniteList'
import AppButton from '@/shared/ui/AppButton.vue'
import AppSelect from '@/shared/ui/AppSelect.vue'
import AppSwitch from '@/shared/ui/AppSwitch.vue'
import ChoiceChips from '@/shared/ui/ChoiceChips.vue'
import DataTable, { type Column } from '@/shared/ui/DataTable.vue'
import EmptyState from '@/shared/ui/EmptyState.vue'
import FilterBar from '@/shared/ui/FilterBar.vue'
import FilterSheet from '@/shared/ui/FilterSheet.vue'
import InfiniteSentinel from '@/shared/ui/InfiniteSentinel.vue'
import ListError from '@/shared/ui/ListError.vue'
import PageHeader from '@/shared/ui/PageHeader.vue'
import PeriodField from '@/shared/ui/PeriodField.vue'
import StatusBadge from '@/shared/ui/StatusBadge.vue'

interface OrderPage {
  items: OrderView[]
  nextCursor: string | null
  summary: { count: number; profit: number }
}

const route = useRoute()
const router = useRouter()
const thisMonth = monthParam(new Date())

/** Filters live in the URL, so going back from a DO keeps them. */
const state = computed(() => parseOrderQuery(route.query, thisMonth))
function setState(s: OrderFilterState) {
  void router.replace({ query: orderQuery(s, thisMonth) })
}

const search = ref(state.value.q)
let timer: ReturnType<typeof setTimeout> | undefined
watch(search, (q) => {
  clearTimeout(timer)
  timer = setTimeout(() => setState({ ...state.value, q }), 300)
})
onBeforeUnmount(() => clearTimeout(timer))

const { data: vehicles } = useVehicles()
const { data: customers } = useCustomers()

const list = useInfiniteList<OrderView, OrderPage>(
  () => ['orders', 'page', orderApiParams(state.value)],
  (cursor) =>
    api<OrderPage>(
      'GET',
      withQuery('/orders/page', { ...orderApiParams(state.value), limit: 30, cursor }),
    ),
)
const summary = computed(() => list.firstPage.value?.summary)

const STATUS_OPTIONS: { value: DoStatus; label: string }[] = (
  ['dibuat', 'berangkat', 'diterima', 'lunas', 'batal'] as DoStatus[]
).map((s) => ({ value: s, label: statusLabel(s) }))

const sheetOpen = ref(false)
const defaults = computed<OrderFilterState>(() => ({
  q: state.value.q,
  month: thisMonth,
  from: null,
  to: null,
  status: null,
  vehicleId: null,
  customerId: null,
  shortage: false,
}))

const chips = computed(() =>
  activeOrderFilters(state.value).map(({ key }) => ({ key, label: chipLabel(key) })),
)
function chipLabel(key: OrderFilterKey): string {
  const s = state.value
  if (key === 'status' && s.status) return statusLabel(s.status)
  if (key === 'vehicleId') return vehicles.value?.find((v) => v.id === s.vehicleId)?.plate ?? 'Truk'
  if (key === 'customerId')
    return customers.value?.find((c) => c.id === s.customerId)?.name ?? 'Customer'
  return 'Ada selisih'
}
function removeChip(key: string) {
  const s = { ...state.value }
  if (key === 'status') s.status = null
  if (key === 'vehicleId') s.vehicleId = null
  if (key === 'customerId') s.customerId = null
  if (key === 'shortage') s.shortage = false
  setState(s)
}
const periodText = computed(() =>
  state.value.month || (state.value.from && state.value.to)
    ? periodLabel(state.value)
    : 'Semua waktu',
)

const vehicleOptions = computed(() => [
  { value: null as number | null, label: 'Semua truk' },
  ...(vehicles.value ?? []).map((v) => ({ value: v.id as number | null, label: v.plate })),
])
const customerOptions = computed(() => [
  { value: null as number | null, label: 'Semua customer' },
  ...(customers.value ?? []).map((c) => ({ value: c.id as number | null, label: c.name })),
])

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

function loadMore() {
  if (list.hasNextPage.value && !list.isFetchingNextPage.value) void list.fetchNextPage()
}
</script>

<template>
  <PageHeader title="DO" subtitle="Delivery order dari dibuat sampai lunas">
    <template #actions>
      <AppButton @click="router.push('/orders/new')"><Plus class="size-4" />DO</AppButton>
    </template>
  </PageHeader>

  <FilterBar
    v-model:search="search"
    search-placeholder="Cari nomor DO atau customer"
    :count="chips.length"
    :period="periodText"
    :chips="chips"
    @open="sheetOpen = true"
    @remove="removeChip"
  />

  <FilterSheet
    v-model:open="sheetOpen"
    title="Filter DO"
    :value="state"
    :defaults="defaults"
    @apply="setState"
  >
    <template #default="{ draft }">
      <PeriodField :model-value="draft" @update:model-value="(p) => Object.assign(draft, p)" />
      <ChoiceChips v-model="draft.status" label="Status" :options="STATUS_OPTIONS" />
      <AppSelect v-model="draft.vehicleId" label="Truk" :options="vehicleOptions" />
      <AppSelect v-model="draft.customerId" label="Customer" :options="customerOptions" />
      <AppSwitch v-model="draft.shortage" label="Hanya yang ada selisih barang" />
    </template>
  </FilterSheet>

  <div v-if="list.isPending.value" class="card overflow-hidden">
    <div v-for="i in 6" :key="i" class="flex items-center gap-3 border-b border-line/70 px-4 py-4">
      <div class="skeleton h-4 w-24 rounded" />
      <div class="skeleton h-3 flex-1 rounded" />
      <div class="skeleton h-5 w-16 rounded-full" />
    </div>
  </div>
  <ListError v-else-if="list.isError.value" :error="list.error.value" @retry="list.refetch()" />
  <div v-else-if="!list.items.value.length" class="card reveal">
    <EmptyState :icon="FileText" title="Tidak ada DO" text="Coba ubah filter atau periode.">
      <AppButton @click="router.push('/orders/new')"><Plus class="size-4" />Buat DO</AppButton>
    </EmptyState>
  </div>
  <template v-else>
    <p class="reveal mb-2 text-sm text-muted">
      {{ summary?.count ?? 0 }} DO · laba
      <span class="tabular font-semibold text-ink">{{ formatRupiah(summary?.profit ?? 0) }}</span>
    </p>
    <div class="card reveal overflow-hidden">
      <DataTable
        :columns="columns"
        :rows="list.items.value"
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
          <RouterLink :to="`/orders/${row.id}`" class="press flex items-center gap-3 px-4 py-3.5">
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
    <InfiniteSentinel
      :loading="list.isFetchingNextPage.value"
      :done="!list.hasNextPage.value"
      @visible="loadMore"
    />
  </template>
</template>
