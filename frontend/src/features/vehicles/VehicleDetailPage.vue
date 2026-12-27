<script setup lang="ts">
import { useQuery } from '@tanstack/vue-query'
import {
  CalendarClock,
  Camera,
  CircleCheck,
  FileText,
  Pencil,
  Navigation,
  Plus,
  Trash2,
  Wrench,
} from 'lucide-vue-next'
import { computed, ref } from 'vue'
import { useRouter } from 'vue-router'
import { api, withQuery } from '@/shared/api/client'
import type { Maintenance, OrderView, Tax, TaxKind, Trip, VehicleRow } from '@/shared/api/types'
import { formatDate, monthLabel, monthParam, todayIso } from '@/shared/lib/date'
import { formatRupiah } from '@/shared/lib/rupiah'
import { statusLabel, statusTone, taxKindLabel } from '@/shared/lib/status'
import { useSubmit } from '@/shared/lib/useSubmit'
import AppButton from '@/shared/ui/AppButton.vue'
import ConfirmDialog from '@/shared/ui/ConfirmDialog.vue'
import EmptyState from '@/shared/ui/EmptyState.vue'
import FormAlert from '@/shared/ui/FormAlert.vue'
import PageHeader from '@/shared/ui/PageHeader.vue'
import StatusBadge from '@/shared/ui/StatusBadge.vue'
import { useVehicle, useVehicleMutations } from './api'
import MaintenanceForm from './MaintenanceForm.vue'
import PayTaxDialog from './PayTaxDialog.vue'
import TaxForm from './TaxForm.vue'
import TripForm from './TripForm.vue'
import VehicleForm from './VehicleForm.vue'
import { useAuth } from '@/features/auth/store'

const auth = useAuth()
const props = defineProps<{ id: number }>()
const router = useRouter()
const { data: v, isPending } = useVehicle(() => props.id)
const month = monthParam(new Date())
const { data: monthRows } = useQuery({
  queryKey: ['reports', 'vehicles', month],
  queryFn: () => api<VehicleRow[]>('GET', `/reports/vehicles?month=${month}`),
})
const { data: orders } = useQuery({
  queryKey: computed(() => ['orders', 'vehicle', props.id]),
  queryFn: () => api<OrderView[]>('GET', withQuery('/orders', { vehicleId: props.id })),
})
const thisMonth = computed(() => monthRows.value?.find((r) => r.vehicleId === props.id))
/** Operational vehicles never carry DOs: show their costs only. */
const operational = computed(() => v.value?.category === 'operasional')

const tab = ref<'maintenance' | 'pajak' | 'jalan' | 'do'>('maintenance')
const editOpen = ref(false)
const mOpen = ref(false)
const mItem = ref<Maintenance | null>(null)
const tOpen = ref(false)
const tItem = ref<Tax | null>(null)
const tPreset = ref<{ kind: TaxKind; dueDate: string } | null>(null)
const payOpen = ref(false)
const payItem = ref<Tax | null>(null)
const tripOpen = ref(false)
const tripItem = ref<Trip | null>(null)
const confirm = ref<{ title: string; message: string; action: () => Promise<unknown> } | null>(null)
const confirmOpen = computed({
  get: () => confirm.value !== null,
  set: (x) => {
    if (!x) confirm.value = null
  },
})

const m = useVehicleMutations()
const { busy, error, run } = useSubmit()

function openMaintenance(item: Maintenance | null) {
  mItem.value = item
  mOpen.value = true
}
function openTax(item: Tax | null, preset: { kind: TaxKind; dueDate: string } | null = null) {
  tItem.value = item
  tPreset.value = preset
  tOpen.value = true
}
function openTrip(item: Trip | null) {
  tripItem.value = item
  tripOpen.value = true
}
function openPay(t: Tax) {
  payItem.value = t
  payOpen.value = true
}

function askDeleteVehicle() {
  confirm.value = {
    title: 'Hapus truk?',
    message:
      'Truk hanya bisa dihapus kalau belum punya DO, maintenance, pajak, atau pengeluaran. Kalau sudah, nonaktifkan saja.',
    action: async () => {
      await run(() => m.remove.mutateAsync(props.id), 'Truk dihapus')
      if (!error.value) await router.replace('/vehicles')
    },
  }
}
const titles = {
  maintenance: 'Hapus maintenance?',
  tax: 'Hapus pajak?',
  trip: 'Hapus uang jalan?',
} as const
function askDelete(kind: keyof typeof titles, id: number) {
  const remove = { maintenance: m.removeMaintenance, tax: m.removeTax, trip: m.removeTrip }[kind]
  confirm.value = {
    title: titles[kind],
    message: 'Data ini akan dihapus. Riwayat perubahan tetap menyimpan isinya.',
    action: () => run(() => remove.mutateAsync(id), 'Data dihapus'),
  }
}
async function doConfirm() {
  await confirm.value?.action()
  confirm.value = null
}

function taxState(t: Tax): { label: string; tone: 'success' | 'warning' | 'danger' | 'neutral' } {
  if (t.paidDate) return { label: `Lunas ${formatDate(t.paidDate)}`, tone: 'success' }
  const days = Math.round((Date.parse(t.dueDate) - Date.parse(todayIso())) / 86_400_000)
  if (days < 0) return { label: `Lewat ${-days} hari`, tone: 'danger' }
  if (days <= 30) return { label: `${days} hari lagi`, tone: 'warning' }
  return { label: 'Belum bayar', tone: 'neutral' }
}
</script>

<template>
  <PageHeader :title="v?.plate ?? 'Kendaraan'" back="/vehicles">
    <template v-if="!v || auth.canEdit(v)" #actions>
      <AppButton variant="secondary" size="sm" :disabled="!v" @click="editOpen = true">
        <Pencil class="size-4" /><span class="hidden sm:inline">Ubah</span>
      </AppButton>
      <AppButton variant="danger" size="sm" :disabled="!v" @click="askDeleteVehicle">
        <Trash2 class="size-4" />
      </AppButton>
    </template>
  </PageHeader>

  <div v-if="isPending" class="hero h-40 animate-pulse" />
  <template v-else-if="v">
    <FormAlert :message="error" class="mb-4" />
    <section class="hero relative overflow-hidden p-5 lg:p-7">
      <div class="absolute -top-16 -right-10 size-48 rounded-full bg-white/5" />
      <div class="relative flex flex-wrap items-end justify-between gap-4">
        <div>
          <p class="text-sm text-white/70">
            {{ [v.kind, v.year].filter(Boolean).join(' · ') || 'Truk' }}
          </p>
          <p class="mt-1 text-xs font-semibold tracking-wider text-white/60 uppercase">
            {{ operational ? 'Biaya' : 'Laba' }} {{ monthLabel(month) }}
          </p>
          <p class="tabular mt-1 text-3xl font-bold">
            {{ formatRupiah(operational ? -(thisMonth?.profit ?? 0) : (thisMonth?.profit ?? 0)) }}
          </p>
        </div>
        <div v-if="!operational" class="flex gap-6 text-sm">
          <div>
            <p class="text-white/60">DO</p>
            <p class="tabular font-semibold">{{ thisMonth?.orderCount ?? 0 }}</p>
          </div>
          <div>
            <p class="text-white/60">Pendapatan</p>
            <p class="tabular font-semibold">{{ formatRupiah(thisMonth?.revenue ?? 0) }}</p>
          </div>
          <div>
            <p class="text-white/60">Biaya truk</p>
            <p class="tabular font-semibold">
              {{
                formatRupiah(
                  (thisMonth?.maintenance ?? 0) +
                    (thisMonth?.taxes ?? 0) +
                    (thisMonth?.expenses ?? 0),
                )
              }}
            </p>
          </div>
        </div>
      </div>
      <div class="relative mt-3 flex gap-1.5">
        <StatusBadge v-if="operational" tone="info" label="Operasional" />
        <StatusBadge v-if="!v.active" tone="neutral" label="Nonaktif" />
      </div>
    </section>

    <div class="mt-5 mb-3 flex items-center justify-between gap-2">
      <div class="inline-flex rounded-full bg-surface p-1 shadow-[var(--shadow-card)]">
        <button
          v-for="t in [
            { k: 'maintenance', l: 'Maintenance' },
            { k: 'pajak', l: 'Pajak' },
            ...(operational ? [{ k: 'jalan', l: 'Uang jalan' } as const] : []),
            ...(operational ? [] : [{ k: 'do', l: 'DO' } as const]),
          ] as const"
          :key="t.k"
          type="button"
          class="h-9 rounded-full px-3 text-sm font-semibold whitespace-nowrap transition sm:px-4"
          :class="tab === t.k ? 'bg-primary-900 text-white' : 'text-muted'"
          @click="tab = t.k"
        >
          {{ t.l }}
        </button>
      </div>
      <AppButton
        v-if="tab === 'maintenance'"
        size="sm"
        aria-label="Catat maintenance"
        @click="openMaintenance(null)"
      >
        <Plus class="size-4" /><span class="hidden sm:inline">Catat</span>
      </AppButton>
      <AppButton v-if="tab === 'pajak'" size="sm" aria-label="Tambah pajak" @click="openTax(null)">
        <Plus class="size-4" /><span class="hidden sm:inline">Pajak</span>
      </AppButton>
      <AppButton
        v-if="tab === 'jalan'"
        size="sm"
        aria-label="Catat uang jalan"
        @click="openTrip(null)"
      >
        <Plus class="size-4" /><span class="hidden sm:inline">Catat</span>
      </AppButton>
    </div>

    <div class="card overflow-hidden">
      <template v-if="tab === 'maintenance'">
        <EmptyState v-if="!v.maintenances.length" :icon="Wrench" title="Belum ada maintenance" />
        <ul v-else class="divide-y divide-line/70">
          <li
            v-for="item in v.maintenances"
            :key="item.id"
            class="flex items-center gap-3 px-4 py-3"
          >
            <button type="button" class="min-w-0 flex-1 text-left" @click="openMaintenance(item)">
              <p class="truncate font-semibold">{{ item.description }}</p>
              <p class="text-xs text-muted">
                {{ formatDate(item.date) }}<span v-if="item.workshop"> · {{ item.workshop }}</span>
                <span v-if="item.odometer"> · {{ item.odometer.toLocaleString('id-ID') }} km</span>
                <span v-if="item.photos.length" class="ml-1 inline-flex items-center gap-0.5">
                  · <Camera class="size-3.5" />{{ item.photos.length }}
                </span>
              </p>
            </button>
            <span class="tabular font-semibold">{{ formatRupiah(item.cost) }}</span>
            <button
              v-if="auth.canEdit(item)"
              type="button"
              class="grid size-8 place-items-center rounded-full text-muted hover:bg-danger-soft hover:text-danger"
              aria-label="Hapus"
              @click="askDelete('maintenance', item.id)"
            >
              <Trash2 class="size-4" />
            </button>
          </li>
        </ul>
      </template>

      <template v-else-if="tab === 'pajak'">
        <EmptyState v-if="!v.taxes.length" :icon="CalendarClock" title="Belum ada data pajak" />
        <ul v-else class="divide-y divide-line/70">
          <li v-for="t in v.taxes" :key="t.id" class="flex items-center gap-3 px-4 py-3">
            <button
              type="button"
              class="min-w-0 flex-1 text-left disabled:cursor-default"
              :disabled="!auth.canEdit(t)"
              @click="openTax(t)"
            >
              <p class="font-semibold">{{ taxKindLabel(t.kind) }}</p>
              <p class="text-xs text-muted">Jatuh tempo {{ formatDate(t.dueDate) }}</p>
              <StatusBadge :tone="taxState(t).tone" :label="taxState(t).label" class="mt-1.5" />
            </button>
            <span v-if="t.paidDate" class="tabular text-right font-semibold">
              {{ formatRupiah(t.cost) }}
            </span>
            <AppButton v-else size="sm" variant="secondary" @click="openPay(t)">
              <CircleCheck class="size-4" />Bayar
            </AppButton>
            <button
              v-if="auth.canEdit(t)"
              type="button"
              class="grid size-8 place-items-center rounded-full text-muted hover:bg-danger-soft hover:text-danger"
              aria-label="Hapus"
              @click="askDelete('tax', t.id)"
            >
              <Trash2 class="size-4" />
            </button>
          </li>
        </ul>
      </template>

      <template v-else-if="tab === 'jalan'">
        <EmptyState
          v-if="!v.trips.length"
          :icon="Navigation"
          title="Belum ada uang jalan"
          text="Catat tanggal, tujuan, dan uang jalan setiap kali kendaraan ini jalan."
        />
        <ul v-else class="divide-y divide-line/70">
          <li v-for="t in v.trips" :key="t.id" class="flex items-center gap-3 px-4 py-3">
            <button
              type="button"
              class="min-w-0 flex-1 text-left disabled:cursor-default"
              :disabled="!auth.canEdit(t)"
              @click="openTrip(t)"
            >
              <p class="truncate font-semibold">Ke {{ t.destination }}</p>
              <p class="truncate text-xs text-muted">
                {{ formatDate(t.date) }}<span v-if="t.notes"> · {{ t.notes }}</span>
              </p>
            </button>
            <span class="tabular font-semibold">{{ formatRupiah(t.amount) }}</span>
            <button
              v-if="auth.canEdit(t)"
              type="button"
              class="grid size-8 place-items-center rounded-full text-muted hover:bg-danger-soft hover:text-danger"
              aria-label="Hapus"
              @click="askDelete('trip', t.id)"
            >
              <Trash2 class="size-4" />
            </button>
          </li>
        </ul>
      </template>

      <template v-else>
        <EmptyState v-if="!orders?.length" :icon="FileText" title="Belum ada DO untuk truk ini" />
        <ul v-else class="divide-y divide-line/70">
          <li v-for="o in orders" :key="o.id">
            <RouterLink :to="`/orders/${o.id}`" class="flex items-center gap-3 px-4 py-3">
              <div class="min-w-0 flex-1">
                <p class="font-semibold">{{ o.number }}</p>
                <p class="truncate text-xs text-muted">
                  {{ formatDate(o.date) }} · {{ o.customer.name }}
                </p>
              </div>
              <StatusBadge :tone="statusTone(o.status)" :label="statusLabel(o.status)" />
              <span class="tabular w-28 text-right font-semibold">{{
                formatRupiah(o.profit)
              }}</span>
            </RouterLink>
          </li>
        </ul>
      </template>
    </div>

    <VehicleForm v-model="editOpen" :vehicle="v" />
    <MaintenanceForm v-model="mOpen" :vehicle-id="v.id" :item="mItem" />
    <TripForm v-model="tripOpen" :vehicle-id="v.id" :item="tripItem" />
    <TaxForm v-model="tOpen" :vehicle-id="v.id" :item="tItem" :preset="tPreset" />
    <PayTaxDialog v-model="payOpen" :tax="payItem" @next="(p) => openTax(null, p)" />
    <ConfirmDialog
      v-model="confirmOpen"
      :title="confirm?.title ?? ''"
      :message="confirm?.message ?? ''"
      :loading="busy"
      @confirm="doConfirm"
    />
  </template>
</template>
