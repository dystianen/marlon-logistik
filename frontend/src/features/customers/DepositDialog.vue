<script setup lang="ts">
import { Pencil, Plus, Trash2, Wallet } from 'lucide-vue-next'
import { computed, reactive, ref, watch } from 'vue'
import type { Customer, Deposit, PaymentMethod } from '@/shared/api/types'
import { formatDate, todayIso } from '@/shared/lib/date'
import { formatRupiah } from '@/shared/lib/rupiah'
import { methodLabel, PAYMENT_METHODS } from '@/shared/lib/status'
import { useSubmit } from '@/shared/lib/useSubmit'
import AppButton from '@/shared/ui/AppButton.vue'
import AppInput from '@/shared/ui/AppInput.vue'
import AppSelect from '@/shared/ui/AppSelect.vue'
import ConfirmDialog from '@/shared/ui/ConfirmDialog.vue'
import FormAlert from '@/shared/ui/FormAlert.vue'
import Modal from '@/shared/ui/Modal.vue'
import RupiahInput from '@/shared/ui/RupiahInput.vue'
import { useDepositMutations, useDeposits } from './api'
import { useAuth } from '@/features/auth/store'

const auth = useAuth()
const props = defineProps<{ customer: Customer | null }>()
const open = defineModel<boolean>({ required: true })

const customerId = computed(() => props.customer?.id ?? null)
const { data, isPending } = useDeposits(customerId)
const m = useDepositMutations()

/** null: list; 'new' or a deposit: the form. */
const editing = ref<Deposit | 'new' | null>(null)
const form = reactive({
  date: todayIso(),
  amount: null as number | null,
  method: 'transfer' as PaymentMethod,
  notes: '',
})
const { busy, error, run } = useSubmit()
const del = useSubmit()
const deleting = ref<Deposit | null>(null)
const deleteOpen = computed({
  get: () => deleting.value !== null,
  set: (v) => {
    if (!v) deleting.value = null
  },
})

watch(open, (v) => {
  if (v) {
    editing.value = null
    del.error.value = null
  }
})

function edit(d: Deposit | 'new') {
  const x = d === 'new' ? null : d
  Object.assign(form, {
    date: x?.date ?? todayIso(),
    amount: x?.amount ?? null,
    method: x?.method ?? 'transfer',
    notes: x?.notes ?? '',
  })
  error.value = null
  editing.value = d
}

async function submit() {
  const c = props.customer
  if (!c) return
  const ok = await run(
    () =>
      m.save.mutateAsync({
        customerId: c.id,
        id: editing.value && editing.value !== 'new' ? editing.value.id : undefined,
        input: {
          date: form.date,
          amount: form.amount ?? 0,
          method: form.method,
          notes: form.notes || null,
        },
      }),
    'Deposit disimpan',
  )
  if (ok) editing.value = null
}

async function remove() {
  const d = deleting.value
  deleting.value = null
  if (d) await del.run(() => m.remove.mutateAsync(d.id), 'Deposit dihapus')
}
</script>

<template>
  <Modal v-model="open" :title="customer ? `Deposit ${customer.name}` : 'Deposit'">
    <!-- Form: add or edit one deposit. -->
    <form v-if="editing" id="deposit-form" class="flex flex-col gap-4" @submit.prevent="submit">
      <FormAlert :message="error" />
      <RupiahInput v-model="form.amount" label="Jumlah deposit" />
      <div class="grid grid-cols-2 gap-3">
        <AppInput v-model="form.date" type="date" label="Tanggal" required />
        <AppSelect v-model="form.method" label="Metode" :options="[...PAYMENT_METHODS]" />
      </div>
      <AppInput v-model="form.notes" label="Catatan" placeholder="Opsional" />
      <p class="rounded-xl bg-bg px-3.5 py-3 text-xs leading-relaxed text-muted">
        Deposit otomatis dipakai untuk membayar DO customer ini saat barangnya diterima. Kalau masih
        ada DO yang sudah diterima tapi belum lunas, deposit langsung dipakai untuk DO tersebut,
        mulai dari yang paling lama.
      </p>
    </form>

    <!-- Summary and history. -->
    <div v-else class="flex flex-col gap-4">
      <FormAlert :message="del.error.value" />
      <div class="hero flex items-center gap-3 rounded-2xl p-4">
        <span class="grid size-11 place-items-center rounded-xl bg-white/15">
          <Wallet class="size-5" />
        </span>
        <div class="min-w-0 flex-1">
          <p class="text-xs text-white/75">Saldo deposit</p>
          <p class="tabular text-2xl font-bold">
            {{ formatRupiah(data?.balance ?? customer?.depositBalance ?? 0) }}
          </p>
        </div>
      </div>
      <div v-if="data" class="grid grid-cols-2 gap-2 text-sm">
        <div class="rounded-xl bg-bg p-3">
          <p class="text-xs text-muted">Total disetor</p>
          <p class="tabular font-bold">{{ formatRupiah(data.totalIn) }}</p>
        </div>
        <div class="rounded-xl bg-bg p-3">
          <p class="text-xs text-muted">Sudah dipakai</p>
          <p class="tabular font-bold">{{ formatRupiah(data.totalUsed) }}</p>
        </div>
      </div>

      <div v-if="isPending" class="h-24 animate-pulse rounded-xl bg-bg" />
      <template v-else-if="data">
        <section>
          <h3 class="mb-1 text-sm font-bold">Setoran</h3>
          <ul v-if="data.deposits.length" class="divide-y divide-line/70">
            <li v-for="d in data.deposits" :key="d.id" class="flex items-center gap-2 py-2.5">
              <div class="min-w-0 flex-1">
                <p class="tabular font-semibold">{{ formatRupiah(d.amount) }}</p>
                <p class="truncate text-xs text-muted">
                  {{ formatDate(d.date) }} · {{ methodLabel(d.method) }}
                  <template v-if="d.notes"> · {{ d.notes }}</template>
                </p>
              </div>
              <button
                v-if="auth.canEdit(d)"
                type="button"
                class="grid size-8 place-items-center rounded-full text-muted hover:bg-bg"
                aria-label="Ubah deposit"
                @click="edit(d)"
              >
                <Pencil class="size-4" />
              </button>
              <button
                v-if="auth.canEdit(d)"
                type="button"
                class="grid size-8 place-items-center rounded-full text-muted hover:bg-danger-soft hover:text-danger"
                aria-label="Hapus deposit"
                @click="deleting = d"
              >
                <Trash2 class="size-4" />
              </button>
            </li>
          </ul>
          <p v-else class="py-2 text-sm text-muted">Belum ada setoran deposit.</p>
        </section>
        <section v-if="data.uses.length">
          <h3 class="mb-1 text-sm font-bold">Dipakai untuk DO</h3>
          <ul class="divide-y divide-line/70">
            <li v-for="u in data.uses" :key="u.paymentId">
              <RouterLink
                :to="`/orders/${u.doId}`"
                class="flex items-center gap-2 py-2.5"
                @click="open = false"
              >
                <span class="min-w-0 flex-1">
                  <span class="block font-semibold">{{ u.doNumber }}</span>
                  <span class="block text-xs text-muted">{{ formatDate(u.date) }}</span>
                </span>
                <span class="tabular font-semibold">−{{ formatRupiah(u.amount) }}</span>
              </RouterLink>
            </li>
          </ul>
        </section>
      </template>
    </div>

    <template #footer>
      <div v-if="editing" class="flex gap-2">
        <AppButton variant="secondary" size="lg" @click="editing = null">Kembali</AppButton>
        <AppButton type="submit" form="deposit-form" size="lg" block :loading="busy"
          >Simpan</AppButton
        >
      </div>
      <AppButton v-else size="lg" block @click="edit('new')">
        <Plus class="size-4" />Tambah deposit
      </AppButton>
    </template>
  </Modal>
  <ConfirmDialog
    v-model="deleteOpen"
    title="Hapus deposit?"
    :message="`Setoran ${formatRupiah(deleting?.amount ?? 0)} akan dihapus. Deposit yang sudah dipakai untuk membayar DO tidak bisa dihapus.`"
    :loading="del.busy.value"
    @confirm="remove"
  />
</template>
