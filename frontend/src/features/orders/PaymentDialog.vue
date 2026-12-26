<script setup lang="ts">
import { reactive, watch } from 'vue'
import type { OrderView, Payment, PaymentMethod } from '@/shared/api/types'
import { todayIso } from '@/shared/lib/date'
import { formatRupiah } from '@/shared/lib/rupiah'
import { PAYMENT_METHODS } from '@/shared/lib/status'
import { useSubmit } from '@/shared/lib/useSubmit'
import AppButton from '@/shared/ui/AppButton.vue'
import AppInput from '@/shared/ui/AppInput.vue'
import AppSelect from '@/shared/ui/AppSelect.vue'
import FormAlert from '@/shared/ui/FormAlert.vue'
import Modal from '@/shared/ui/Modal.vue'
import RupiahInput from '@/shared/ui/RupiahInput.vue'
import { useOrderMutations } from './api'

const props = defineProps<{ order: OrderView | null; payment?: Payment | null }>()
const open = defineModel<boolean>({ required: true })

const form = reactive({
  date: todayIso(),
  amount: null as number | null,
  method: 'transfer' as PaymentMethod,
  notes: '',
})
const { savePayment } = useOrderMutations()
const { busy, error, run } = useSubmit()

const remaining = () => {
  const o = props.order
  if (!o) return 0
  return o.price - o.paid + (props.payment?.amount ?? 0)
}

watch(open, (v) => {
  if (!v) return
  const p = props.payment
  Object.assign(form, {
    date: p?.date ?? todayIso(),
    amount: p?.amount ?? (remaining() || null),
    method: p?.method ?? 'transfer',
    notes: p?.notes ?? '',
  })
  error.value = null
})

async function submit() {
  const o = props.order
  if (!o) return
  const ok = await run(
    () =>
      savePayment.mutateAsync({
        orderId: o.id,
        id: props.payment?.id,
        input: {
          date: form.date,
          amount: form.amount ?? 0,
          method: form.method,
          notes: form.notes || null,
        },
      }),
    'Pembayaran dicatat',
  )
  if (ok) open.value = false
}
</script>

<template>
  <Modal v-model="open" :title="payment ? 'Ubah pembayaran' : 'Catat pembayaran'">
    <form id="payment-form" class="flex flex-col gap-4" @submit.prevent="submit">
      <FormAlert :message="error" />
      <div v-if="order" class="rounded-xl bg-bg px-4 py-3 text-sm">
        <p class="font-semibold">{{ order.number }} · {{ order.customer.name }}</p>
        <p class="text-muted">
          Sisa tagihan
          <span class="tabular font-semibold text-ink">{{ formatRupiah(remaining()) }}</span>
        </p>
      </div>
      <RupiahInput v-model="form.amount" label="Jumlah" />
      <div class="grid grid-cols-2 gap-3">
        <AppInput v-model="form.date" type="date" label="Tanggal" required />
        <AppSelect v-model="form.method" label="Metode" :options="[...PAYMENT_METHODS]" />
      </div>
      <AppInput v-model="form.notes" label="Catatan" placeholder="Opsional" />
    </form>
    <template #footer>
      <AppButton type="submit" form="payment-form" size="lg" block :loading="busy"
        >Simpan</AppButton
      >
    </template>
  </Modal>
</template>
