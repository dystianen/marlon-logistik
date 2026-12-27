<script setup lang="ts">
import {
  Ban,
  Check,
  ClipboardCheck,
  MapPin,
  Pencil,
  Plus,
  Trash2,
  TriangleAlert,
  Truck,
} from 'lucide-vue-next'
import { computed, ref } from 'vue'
import { useRouter } from 'vue-router'
import type { Payment } from '@/shared/api/types'
import { formatDate } from '@/shared/lib/date'
import { formatRupiah } from '@/shared/lib/rupiah'
import {
  DO_STEPS,
  methodLabel,
  paymentLabel,
  paymentTone,
  statusLabel,
  statusTone,
} from '@/shared/lib/status'
import { useSubmit } from '@/shared/lib/useSubmit'
import AppButton from '@/shared/ui/AppButton.vue'
import ConfirmDialog from '@/shared/ui/ConfirmDialog.vue'
import FormAlert from '@/shared/ui/FormAlert.vue'
import PageHeader from '@/shared/ui/PageHeader.vue'
import StatusBadge from '@/shared/ui/StatusBadge.vue'
import { useOrder, useOrderMutations, usePayments, useReceipt } from './api'
import CancelDialog from './CancelDialog.vue'
import PaymentDialog from './PaymentDialog.vue'
import PhotoPicker from '@/shared/ui/PhotoPicker.vue'
import { useAuth } from '@/features/auth/store'

const auth = useAuth()
const props = defineProps<{ id: number }>()
const router = useRouter()
const { data: o, isPending } = useOrder(() => props.id)
const { data: receipt, refetch: refetchReceipt } = useReceipt(
  () => props.id,
  () => o.value?.profitFinal === true,
)
const { data: payments } = usePayments(() => props.id)
const m = useOrderMutations()
const { busy, error, run } = useSubmit()

const payOpen = ref(false)
const payItem = ref<Payment | null>(null)
const cancelOpen = ref(false)
const confirm = ref<null | 'order' | 'receipt' | { payment: number }>(null)
const confirmOpen = computed({
  get: () => confirm.value !== null,
  set: (v) => {
    if (!v) confirm.value = null
  },
})

const stepIndex = computed(() => (o.value ? DO_STEPS.indexOf(o.value.status) : -1))
const remaining = computed(() => (o.value ? o.value.price - o.value.paid : 0))
const received = computed(() => new Map(receipt.value?.items.map((i) => [i.doItemId, i]) ?? []))

function openPayment(p: Payment | null) {
  payItem.value = p
  payOpen.value = true
}

async function depart() {
  await run(() => m.depart.mutateAsync(props.id), 'Truk berangkat')
}

const confirmText = computed(() => {
  const c = confirm.value
  if (c === 'order')
    return {
      title: 'Hapus DO?',
      message:
        'DO beserta penerimaan, foto, dan pembayarannya akan dihapus. Riwayat perubahan tetap menyimpan isinya.',
    }
  if (c === 'receipt')
    return {
      title: 'Hapus penerimaan?',
      message: 'Status DO kembali ke Berangkat dan foto surat jalan ikut terhapus.',
    }
  return { title: 'Hapus pembayaran?', message: 'Pembayaran ini akan dihapus.' }
})

async function doConfirm() {
  const c = confirm.value
  if (c === 'order') {
    await run(() => m.remove.mutateAsync(props.id), 'DO dihapus')
    if (!error.value) await router.replace('/orders')
  } else if (c === 'receipt') {
    await run(() => m.removeReceipt.mutateAsync(props.id), 'Penerimaan dihapus')
  } else if (c) {
    await run(() => m.removePayment.mutateAsync(c.payment), 'Pembayaran dihapus')
  }
  confirm.value = null
}

const qty = (s: string) => s.replace(/\.00$/, '').replace('.', ',')
</script>

<template>
  <PageHeader
    :title="o?.number ?? 'DO'"
    :subtitle="o ? formatDate(o.date) : undefined"
    back="/orders"
  >
    <template #actions>
      <AppButton
        v-if="o && o.status !== 'batal' && auth.canEdit(o)"
        variant="secondary"
        size="sm"
        @click="router.push(`/orders/${id}/edit`)"
      >
        <Pencil class="size-4" /><span class="hidden sm:inline">Ubah</span>
      </AppButton>
      <AppButton
        v-if="!o || auth.canEdit(o)"
        variant="danger"
        size="sm"
        :disabled="!o"
        @click="confirm = 'order'"
      >
        <Trash2 class="size-4" />
      </AppButton>
    </template>
  </PageHeader>

  <div v-if="isPending" class="card h-48 animate-pulse" />
  <div
    v-else-if="o"
    class="grid grid-cols-1 gap-4 lg:grid-cols-[1fr_22rem] lg:items-start [&>*]:min-w-0"
  >
    <div class="flex flex-col gap-4">
      <FormAlert :message="error" />

      <div
        v-if="o.status === 'batal'"
        class="flex items-start gap-3 rounded-[var(--radius-card)] bg-danger-soft p-4 text-danger"
      >
        <Ban class="mt-0.5 size-5 shrink-0" />
        <div>
          <p class="font-bold">DO dibatalkan</p>
          <p class="text-sm">{{ o.cancelReason }}</p>
        </div>
      </div>
      <ol v-else class="card flex items-center justify-between gap-1 p-4">
        <li
          v-for="(s, i) in DO_STEPS"
          :key="s"
          class="flex flex-1 flex-col items-center gap-1.5 text-center"
        >
          <div class="flex w-full items-center">
            <span
              class="h-0.5 flex-1"
              :class="i === 0 ? '' : i <= stepIndex ? 'bg-primary-700' : 'bg-line'"
            />
            <span
              class="grid size-8 shrink-0 place-items-center rounded-full text-xs font-bold"
              :class="
                i < stepIndex
                  ? 'bg-primary-700 text-white'
                  : i === stepIndex
                    ? 'bg-primary-900 text-white ring-4 ring-primary-100'
                    : 'bg-bg text-muted'
              "
            >
              <Check v-if="i < stepIndex || o.status === 'lunas'" class="size-4" />
              <template v-else>{{ i + 1 }}</template>
            </span>
            <span
              class="h-0.5 flex-1"
              :class="i === DO_STEPS.length - 1 ? '' : i < stepIndex ? 'bg-primary-700' : 'bg-line'"
            />
          </div>
          <span
            class="text-[11px] font-semibold"
            :class="i <= stepIndex ? 'text-ink' : 'text-muted'"
          >
            {{ statusLabel(s) }}
          </span>
        </li>
      </ol>

      <div v-if="o.status !== 'batal'" class="flex flex-wrap gap-2">
        <AppButton v-if="o.status === 'dibuat'" :loading="busy" @click="depart">
          <Truck class="size-4" />Berangkat
        </AppButton>
        <AppButton
          v-if="o.status === 'dibuat' || o.status === 'berangkat'"
          @click="router.push(`/orders/${id}/receipt`)"
        >
          <ClipboardCheck class="size-4" />Catat penerimaan
        </AppButton>
        <AppButton v-if="remaining > 0" variant="secondary" @click="openPayment(null)">
          <Plus class="size-4" />Pembayaran
        </AppButton>
        <AppButton
          v-if="!o.profitFinal && !o.paid && auth.canEdit(o)"
          variant="ghost"
          class="text-danger"
          @click="cancelOpen = true"
        >
          <Ban class="size-4" />Batalkan
        </AppButton>
      </div>

      <section class="card p-4 lg:p-5">
        <div class="mb-3 flex items-start justify-between gap-3">
          <div>
            <p class="text-lg font-bold">{{ o.customer.name }}</p>
            <p class="flex flex-wrap items-center gap-x-3 gap-y-0.5 text-sm text-muted">
              <span class="inline-flex items-center gap-1 whitespace-nowrap">
                <Truck class="size-3.5" />{{ o.vehicle.plate }}
              </span>
              <span
                v-if="o.origin || o.destination"
                class="inline-flex items-center gap-1 whitespace-nowrap"
              >
                <MapPin class="size-3.5" />{{ o.origin ?? '?' }} → {{ o.destination ?? '?' }}
              </span>
            </p>
          </div>
          <StatusBadge :tone="statusTone(o.status)" :label="statusLabel(o.status)" />
        </div>
        <table class="w-full text-sm">
          <thead>
            <tr class="border-b border-line text-left text-xs text-muted">
              <th class="py-2 font-semibold">Barang</th>
              <th class="py-2 text-right font-semibold">Dikirim</th>
              <th v-if="receipt" class="py-2 text-right font-semibold">Diterima</th>
            </tr>
          </thead>
          <tbody>
            <tr
              v-for="item in o.items"
              :key="item.id"
              class="border-b border-line/60 last:border-0"
            >
              <td class="py-2.5 font-medium">{{ item.name }}</td>
              <td class="tabular py-2.5 text-right">{{ qty(item.qty) }} {{ item.unit }}</td>
              <td
                v-if="receipt"
                class="tabular py-2.5 text-right"
                :class="received.get(item.id)?.shortage !== '0.00' && 'font-bold text-danger'"
              >
                {{ qty(received.get(item.id)?.qtyReceived ?? item.qty) }} {{ item.unit }}
                <span v-if="received.get(item.id)?.shortage !== '0.00'" class="block text-xs">
                  kurang {{ qty(received.get(item.id)?.shortage ?? '0') }}
                </span>
              </td>
            </tr>
          </tbody>
        </table>
        <p v-if="o.notes" class="mt-3 rounded-xl bg-bg px-3 py-2 text-sm text-ink/80">
          {{ o.notes }}
        </p>
      </section>

      <section v-if="receipt" class="card p-4 lg:p-5">
        <div class="mb-3 flex items-center justify-between">
          <h2 class="font-bold">Penerimaan</h2>
          <div v-if="auth.canEdit(receipt)" class="flex gap-1">
            <AppButton size="sm" variant="ghost" @click="router.push(`/orders/${id}/receipt`)">
              <Pencil class="size-4" />Ubah
            </AppButton>
            <AppButton size="sm" variant="ghost" class="text-danger" @click="confirm = 'receipt'">
              <Trash2 class="size-4" />
            </AppButton>
          </div>
        </div>
        <dl class="grid grid-cols-2 gap-y-2 text-sm">
          <dt class="text-muted">Tanggal diterima</dt>
          <dd class="text-right font-medium">{{ formatDate(receipt.date) }}</dd>
          <dt class="text-muted">Penerima</dt>
          <dd class="text-right font-medium">{{ receipt.receiverName }}</dd>
          <dt class="text-muted">No. surat jalan</dt>
          <dd class="text-right font-medium">{{ receipt.deliveryNoteNumber ?? '–' }}</dd>
        </dl>
        <p
          v-if="o.hasShortage"
          class="mt-3 flex items-center gap-2 text-sm font-semibold text-danger"
        >
          <TriangleAlert class="size-4" />Ada selisih barang
        </p>
        <p v-if="receipt.notes" class="mt-3 rounded-xl bg-bg px-3 py-2 text-sm">
          {{ receipt.notes }}
        </p>
        <div class="mt-4">
          <PhotoPicker
            :photos="receipt.photos"
            :upload-path="`/orders/${o.id}/receipt/photos`"
            :delete-path="(p) => `/photos/${p}`"
            @changed="refetchReceipt()"
          />
        </div>
      </section>
    </div>

    <aside class="flex flex-col gap-4 lg:sticky lg:top-8">
      <section class="hero p-5">
        <p class="text-xs font-semibold tracking-wider text-white/60 uppercase">
          Laba DO <span v-if="!o.profitFinal && o.status !== 'batal'">· sementara</span>
        </p>
        <p class="tabular mt-1 text-3xl font-bold">{{ formatRupiah(o.profit) }}</p>
        <dl class="mt-4 grid grid-cols-2 gap-y-1.5 text-sm">
          <dt class="text-white/60">Harga</dt>
          <dd class="tabular text-right" :class="o.status === 'batal' && 'line-through opacity-60'">
            {{ formatRupiah(o.price) }}
          </dd>
          <dt class="text-white/60">Modal berangkat</dt>
          <dd class="tabular text-right">−{{ formatRupiah(o.departureCost) }}</dd>
          <dt class="text-white/60">Jasa muat</dt>
          <dd class="tabular text-right">−{{ formatRupiah(o.loadingFee) }}</dd>
          <dt class="text-white/60">Jasa bongkar</dt>
          <dd class="tabular text-right">
            {{ o.profitFinal ? `−${formatRupiah(o.unloadingFee)}` : 'belum' }}
          </dd>
        </dl>
      </section>

      <section class="card p-4 lg:p-5">
        <div class="mb-3 flex items-center justify-between">
          <h2 class="font-bold">Pembayaran</h2>
          <StatusBadge
            :tone="paymentTone(o.paymentStatus)"
            :label="paymentLabel(o.paymentStatus)"
          />
        </div>
        <div class="mb-3 grid grid-cols-2 gap-2 text-sm">
          <div class="rounded-xl bg-bg p-3">
            <p class="text-xs text-muted">{{ o.profitFinal ? 'Dibayar' : 'Uang muka' }}</p>
            <p class="tabular font-bold">{{ formatRupiah(o.paid) }}</p>
          </div>
          <div class="rounded-xl bg-bg p-3">
            <p class="text-xs text-muted">Sisa</p>
            <p class="tabular font-bold" :class="remaining > 0 && 'text-warning'">
              {{ formatRupiah(remaining) }}
            </p>
          </div>
        </div>
        <ul v-if="payments?.length" class="divide-y divide-line/70">
          <li v-for="p in payments" :key="p.id" class="flex items-center gap-2 py-2.5">
            <!-- Deposit payments are made by the server; they can only be deleted. -->
            <button
              type="button"
              class="min-w-0 flex-1 text-left disabled:cursor-default"
              :disabled="p.method === 'deposit' || !auth.canEdit(p)"
              @click="openPayment(p)"
            >
              <p class="tabular font-semibold">{{ formatRupiah(p.amount) }}</p>
              <p class="text-xs text-muted">
                {{ formatDate(p.date) }} ·
                {{ p.method === 'deposit' ? 'Dari deposit customer' : methodLabel(p.method) }}
                <template v-if="!o.profitFinal"> · uang muka</template>
              </p>
            </button>
            <button
              v-if="auth.canEdit(p)"
              type="button"
              class="grid size-8 place-items-center rounded-full text-muted hover:bg-danger-soft hover:text-danger"
              aria-label="Hapus pembayaran"
              @click="confirm = { payment: p.id }"
            >
              <Trash2 class="size-4" />
            </button>
          </li>
        </ul>
        <p v-else class="text-sm text-muted">Belum ada pembayaran.</p>
      </section>
    </aside>

    <PaymentDialog v-model="payOpen" :order="o" :payment="payItem" />
    <CancelDialog v-model="cancelOpen" :order-id="o.id" />
    <ConfirmDialog
      v-model="confirmOpen"
      :title="confirmText.title"
      :message="confirmText.message"
      :loading="busy"
      @confirm="doConfirm"
    />
  </div>
</template>
