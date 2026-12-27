<script setup lang="ts">
import { useQuery } from '@tanstack/vue-query'
import {
  ArrowUpRight,
  CalendarClock,
  ClipboardCheck,
  FilePlus2,
  HandCoins,
  Receipt,
  Truck,
  Wallet,
  Wrench,
} from 'lucide-vue-next'
import { computed, ref } from 'vue'
import { useRouter } from 'vue-router'
import { useAuth } from '@/features/auth/store'
import InstallBanner from '@/features/install/InstallBanner.vue'
import ExpenseForm from '@/features/expenses/ExpenseForm.vue'
import { useOrders } from '@/features/orders/api'
import PaymentDialog from '@/features/orders/PaymentDialog.vue'
import { useVehicles } from '@/features/vehicles/api'
import MaintenanceForm from '@/features/vehicles/MaintenanceForm.vue'
import TaxForm from '@/features/vehicles/TaxForm.vue'
import { api } from '@/shared/api/client'
import type { Dashboard, MonthCosts, OrderView, Vehicle, VehicleCategory } from '@/shared/api/types'
import { formatDate, greeting, monthLabel, monthParam } from '@/shared/lib/date'
import { percentChange } from '@/shared/lib/charts'
import { formatRupiah, formatRupiahShort } from '@/shared/lib/rupiah'
import { statusLabel, statusTone, taxKindLabel } from '@/shared/lib/status'
import Modal from '@/shared/ui/Modal.vue'
import StatCard from '@/shared/ui/StatCard.vue'
import StatusBadge from '@/shared/ui/StatusBadge.vue'
import CostDonut from './CostDonut.vue'
import PickDialog from './PickDialog.vue'
import TrendChart from './TrendChart.vue'
import VehicleProfitBars from './VehicleProfitBars.vue'

const router = useRouter()
const auth = useAuth()
const { data: d, isPending } = useQuery({
  queryKey: ['dashboard'],
  queryFn: () => api<Dashboard>('GET', '/dashboard'),
})
const month = monthLabel(monthParam(new Date()))

/** Costs and per-truck profit: all vehicles, or only lintas / operasional. */
const costFilter = ref<VehicleCategory | null>(null)
const COST_FILTERS: { value: VehicleCategory | null; label: string }[] = [
  { value: null, label: 'Semua' },
  { value: 'lintas', label: 'Lintas' },
  { value: 'operasional', label: 'Operasional' },
]
const { data: filteredCosts } = useQuery({
  queryKey: computed(() => ['dashboard', 'costs', costFilter.value]),
  queryFn: () => api<MonthCosts>('GET', `/dashboard/costs?category=${costFilter.value}`),
  enabled: computed(() => costFilter.value !== null),
})
const costs = computed(() => {
  if (costFilter.value === null)
    return d.value
      ? {
          breakdown: d.value.costBreakdown,
          revenue: d.value.monthRevenue,
          profit: d.value.monthProfit,
        }
      : null
  const f = filteredCosts.value
  return f && f.category === costFilter.value
    ? { breakdown: f.costBreakdown, revenue: f.revenue, profit: f.profit }
    : null
})
const vehicleRows = computed(() =>
  (d.value?.vehicleProfit ?? [])
    .filter((r) => costFilter.value === null || r.category === costFilter.value)
    .slice(0, 5),
)
const delta = computed(() =>
  d.value ? percentChange(d.value.monthProfit, d.value.prevMonthProfit) : null,
)
const firstName = computed(() => (auth.user?.name ?? '').split(' ')[0])

// Quick actions
const { data: onRoad } = useOrders(() => ({ status: 'berangkat' }))
const { data: allOrders } = useOrders(() => ({}))
const { data: vehicles } = useVehicles(true)
const unpaid = computed(() =>
  (allOrders.value ?? []).filter((o) => o.status !== 'batal' && o.paid < o.price),
)

const pickReceipt = ref(false)
const pickPayment = ref(false)
const costSheet = ref(false)
const pickVehicle = ref<null | 'maintenance' | 'tax'>(null)
const pickVehicleOpen = computed({
  get: () => pickVehicle.value !== null,
  set: (v) => {
    if (!v) pickVehicle.value = null
  },
})
const vehicleFor = ref<number>(0)
const maintenanceOpen = ref(false)
const taxOpen = ref(false)
const expenseOpen = ref(false)
const paymentOrder = ref<OrderView | null>(null)
const paymentOpen = ref(false)

function chooseCost(kind: 'maintenance' | 'tax' | 'expense') {
  costSheet.value = false
  if (kind === 'expense') expenseOpen.value = true
  else pickVehicle.value = kind
}
function onVehicle(v: Vehicle) {
  vehicleFor.value = v.id
  if (pickVehicle.value === 'maintenance') maintenanceOpen.value = true
  else taxOpen.value = true
}
function onPaymentOrder(o: OrderView) {
  paymentOrder.value = o
  paymentOpen.value = true
}

const actions = [
  { label: 'DO baru', icon: FilePlus2, run: () => router.push('/orders/new') },
  { label: 'Penerimaan', icon: ClipboardCheck, run: () => (pickReceipt.value = true) },
  { label: 'Biaya', icon: Wallet, run: () => (costSheet.value = true) },
  { label: 'Pembayaran', icon: HandCoins, run: () => (pickPayment.value = true) },
]
</script>

<template>
  <div class="mb-5 flex items-end justify-between gap-3">
    <div>
      <p class="text-sm text-muted">{{ greeting() }}{{ firstName ? ',' : '' }}</p>
      <h1 class="text-[22px] leading-tight font-bold lg:text-[26px]">
        {{ firstName || 'Selamat datang' }}
      </h1>
    </div>
  </div>

  <InstallBanner />

  <div class="stagger grid grid-cols-1 gap-4 lg:grid-cols-12 [&>*]:min-w-0">
    <RouterLink
      to="/reports"
      class="hero relative overflow-hidden p-5 lg:col-span-6 lg:row-span-2 lg:p-7"
    >
      <div class="absolute -top-20 -right-16 size-56 rounded-full bg-white/6" />
      <div class="absolute -right-6 -bottom-24 size-48 rounded-full bg-white/4" />
      <div class="relative flex h-full flex-col justify-between gap-6">
        <div class="flex items-start justify-between">
          <p class="text-sm font-medium text-white/75">Laba {{ month }}</p>
          <span class="grid size-9 place-items-center rounded-full bg-white text-primary-900">
            <ArrowUpRight class="size-5" />
          </span>
        </div>
        <div>
          <p class="tabular text-[34px] leading-none font-bold lg:text-[42px]">
            {{ isPending ? '…' : formatRupiah(d?.monthProfit ?? 0) }}
          </p>
          <p class="mt-2 flex flex-wrap items-center gap-2 text-sm text-white/75">
            <span
              v-if="delta !== null"
              class="rounded-full bg-white/15 px-2 py-0.5 text-xs font-bold text-white"
            >
              {{ delta >= 0 ? '▲' : '▼' }} {{ Math.abs(delta) }}%
            </span>
            <span v-if="delta !== null">dari bulan lalu ·</span>
            Pendapatan DO {{ formatRupiah(d?.monthRevenue ?? 0) }}
          </p>
        </div>
      </div>
    </RouterLink>

    <div class="grid grid-cols-3 gap-3 lg:col-span-6">
      <RouterLink to="/orders">
        <StatCard label="DO jalan" :value="String(d?.ordersOnRoad ?? 0)" :icon="Truck" />
      </RouterLink>
      <RouterLink to="/receivables">
        <StatCard
          label="Belum lunas"
          :value="formatRupiahShort(d?.receivablesTotal ?? 0)"
          :icon="HandCoins"
          :tone="(d?.receivablesTotal ?? 0) > 0 ? 'warning' : 'default'"
        />
      </RouterLink>
      <RouterLink to="/vehicles">
        <StatCard
          label="Pajak dekat"
          :value="String(d?.taxesDue.length ?? 0)"
          :icon="CalendarClock"
          :tone="
            d?.taxesDue.some((t) => t.daysLeft < 0)
              ? 'danger'
              : d?.taxesDue.length
                ? 'warning'
                : 'default'
          "
        />
      </RouterLink>
    </div>

    <section class="lg:col-span-6">
      <h2 class="mb-2 text-sm font-bold text-ink/80">Aksi cepat</h2>
      <div class="grid grid-cols-4 gap-2">
        <button
          v-for="a in actions"
          :key="a.label"
          type="button"
          class="card press flex min-w-0 flex-col items-center gap-2 px-0.5 py-3"
          @click="a.run"
        >
          <span
            class="grid size-10 place-items-center rounded-2xl bg-primary-50 text-accent sm:size-11"
          >
            <component :is="a.icon" class="size-5" />
          </span>
          <span
            class="w-full text-center text-[clamp(10px,2.6vw,12px)] leading-tight font-semibold whitespace-nowrap"
          >
            {{ a.label }}
          </span>
        </button>
      </div>
    </section>

    <section class="card p-4 lg:col-span-12 lg:p-5">
      <div class="mb-3 flex items-baseline justify-between">
        <h2 class="text-sm font-bold">Pendapatan & laba</h2>
        <span class="text-xs text-muted">6 bulan terakhir</span>
      </div>
      <TrendChart v-if="d" :points="d.trend" />
    </section>

    <div
      class="glass flex flex-wrap items-center justify-between gap-2 rounded-[22px] py-1.5 pr-1.5 pl-4 lg:col-span-12"
    >
      <h2 class="text-sm font-bold">Biaya &amp; laba {{ month }}</h2>
      <div class="inline-flex rounded-full bg-bg p-1" role="group" aria-label="Filter tipe armada">
        <button
          v-for="f in COST_FILTERS"
          :key="f.label"
          type="button"
          class="press h-8 rounded-full px-3.5 text-xs font-semibold transition"
          :class="
            costFilter === f.value ? 'bg-primary-900 text-white' : 'text-muted hover:text-ink'
          "
          :aria-pressed="costFilter === f.value"
          @click="costFilter = f.value"
        >
          {{ f.label }}
        </button>
      </div>
    </div>

    <section class="card p-4 lg:col-span-6 lg:p-5">
      <div class="mb-3 flex items-baseline justify-between gap-2">
        <h2 class="text-sm font-bold">Biaya {{ month }}</h2>
        <span v-if="costFilter === 'lintas'" class="text-xs text-muted">Truk lintas saja</span>
        <span v-else-if="costFilter === 'operasional'" class="text-xs text-muted">
          Kendaraan operasional saja
        </span>
      </div>
      <CostDonut
        v-if="costs"
        :breakdown="costs.breakdown"
        :revenue="costs.revenue"
        :profit="costs.profit"
      />
      <div v-else class="skeleton h-40 rounded-2xl" />
      <p v-if="costFilter" class="mt-3 text-[11px] text-muted">
        Hanya biaya yang tercatat pada kendaraan. Pengeluaran umum seperti gaji dan sewa ada di
        "Semua".
      </p>
    </section>

    <section class="card p-4 lg:col-span-6 lg:p-5">
      <div class="mb-3 flex items-baseline justify-between">
        <h2 class="text-sm font-bold">Laba per truk</h2>
        <span class="text-xs text-muted">{{ month }}</span>
      </div>
      <VehicleProfitBars v-if="d" :rows="vehicleRows" />
    </section>

    <section v-if="d?.taxesDue.length" class="card p-4 lg:col-span-5">
      <h2 class="mb-2 text-sm font-bold">Pajak jatuh tempo</h2>
      <ul class="divide-y divide-line/70">
        <li v-for="t in d.taxesDue" :key="t.id">
          <RouterLink :to="`/vehicles/${t.vehicle.id}`" class="flex items-center gap-3 py-2.5">
            <div class="min-w-0 flex-1">
              <p class="font-semibold">{{ t.vehicle.plate }}</p>
              <p class="text-xs text-muted">
                {{ taxKindLabel(t.kind) }} · {{ formatDate(t.dueDate) }}
              </p>
            </div>
            <StatusBadge
              :tone="t.daysLeft < 0 ? 'danger' : 'warning'"
              :label="
                t.daysLeft < 0
                  ? `Lewat ${-t.daysLeft} hari`
                  : t.daysLeft === 0
                    ? 'Hari ini'
                    : `${t.daysLeft} hari lagi`
              "
            />
          </RouterLink>
        </li>
      </ul>
    </section>

    <section class="card p-4" :class="d?.taxesDue.length ? 'lg:col-span-7' : 'lg:col-span-12'">
      <div class="mb-2 flex items-center justify-between">
        <h2 class="text-sm font-bold">DO terbaru</h2>
        <RouterLink to="/orders" class="text-sm font-semibold text-accent">Semua</RouterLink>
      </div>
      <p v-if="!d?.recentOrders.length" class="py-6 text-center text-sm text-muted">
        Belum ada DO.
      </p>
      <ul class="divide-y divide-line/70">
        <li v-for="o in d?.recentOrders" :key="o.id">
          <RouterLink :to="`/orders/${o.id}`" class="flex items-center gap-3 py-2.5">
            <div class="min-w-0 flex-1">
              <p class="font-semibold">{{ o.number }}</p>
              <p class="truncate text-xs text-muted">
                {{ o.customer.name }} · {{ o.vehicle.plate }}
              </p>
            </div>
            <StatusBadge :tone="statusTone(o.status)" :label="statusLabel(o.status)" />
            <span class="tabular hidden w-28 text-right text-sm font-semibold sm:block">
              {{ formatRupiah(o.profit) }}
            </span>
          </RouterLink>
        </li>
      </ul>
    </section>
  </div>

  <PickDialog
    v-model="pickReceipt"
    title="Catat penerimaan untuk DO"
    :items="onRoad ?? []"
    empty="Tidak ada DO yang sedang berangkat."
    @pick="(o) => router.push(`/orders/${o.id}/receipt`)"
  >
    <template #default="{ item }">
      <p class="font-semibold">{{ item.number }} · {{ item.vehicle.plate }}</p>
      <p class="truncate text-xs text-muted">
        {{ item.customer.name }} · {{ formatDate(item.date) }}
      </p>
    </template>
  </PickDialog>
  <PickDialog
    v-model="pickPayment"
    title="Pembayaran untuk DO"
    :items="unpaid"
    empty="Semua DO sudah lunas."
    @pick="onPaymentOrder"
  >
    <template #default="{ item }">
      <p class="font-semibold">{{ item.number }} · {{ item.customer.name }}</p>
      <p class="text-xs text-muted">Sisa {{ formatRupiah(item.price - item.paid) }}</p>
    </template>
  </PickDialog>
  <PickDialog
    v-model="pickVehicleOpen"
    :title="pickVehicle === 'tax' ? 'Pajak untuk truk' : 'Maintenance untuk truk'"
    :items="vehicles ?? []"
    empty="Belum ada truk."
    @pick="onVehicle"
  >
    <template #default="{ item }">
      <p class="font-semibold">{{ item.plate }}</p>
      <p class="text-xs text-muted">{{ item.kind ?? 'Truk' }}</p>
    </template>
  </PickDialog>
  <Modal v-model="costSheet" title="Catat biaya">
    <div class="flex flex-col gap-2">
      <button
        v-for="c in [
          { k: 'maintenance', l: 'Maintenance', d: 'Servis dan perbaikan truk', i: Wrench },
          { k: 'tax', l: 'Pajak kendaraan', d: 'STNK, KIR', i: CalendarClock },
          { k: 'expense', l: 'Pengeluaran bulanan', d: 'Gaji, sewa, listrik, lainnya', i: Receipt },
        ] as const"
        :key="c.k"
        type="button"
        class="flex items-center gap-3 rounded-2xl bg-bg p-3.5 text-left hover:bg-primary-50"
        @click="chooseCost(c.k)"
      >
        <span class="grid size-11 place-items-center rounded-xl bg-surface text-accent">
          <component :is="c.i" class="size-5" />
        </span>
        <span>
          <span class="block font-semibold">{{ c.l }}</span>
          <span class="block text-xs text-muted">{{ c.d }}</span>
        </span>
      </button>
    </div>
  </Modal>
  <MaintenanceForm v-model="maintenanceOpen" :vehicle-id="vehicleFor" />
  <TaxForm v-model="taxOpen" :vehicle-id="vehicleFor" />
  <ExpenseForm v-model="expenseOpen" />
  <PaymentDialog v-model="paymentOpen" :order="paymentOrder" />
</template>
