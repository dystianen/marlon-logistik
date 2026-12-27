<script setup lang="ts">
import { CircleCheck } from 'lucide-vue-next'
import { computed, reactive, ref, watch } from 'vue'
import { useRouter } from 'vue-router'
import { todayIso } from '@/shared/lib/date'
import { useSubmit } from '@/shared/lib/useSubmit'
import AppButton from '@/shared/ui/AppButton.vue'
import AppInput from '@/shared/ui/AppInput.vue'
import FormAlert from '@/shared/ui/FormAlert.vue'
import { inputClass } from '@/shared/ui/inputClass'
import PageHeader from '@/shared/ui/PageHeader.vue'
import RupiahInput from '@/shared/ui/RupiahInput.vue'
import { useOrder, useOrderMutations, useReceipt } from './api'
import PhotoPicker from '@/shared/ui/PhotoPicker.vue'

const props = defineProps<{ id: number }>()
const router = useRouter()
const { data: order } = useOrder(() => props.id)
const hasReceipt = ref(false)
const { data: receipt, refetch } = useReceipt(
  () => props.id,
  () => hasReceipt.value,
)

const form = reactive({
  date: todayIso(),
  receiverName: '',
  unloadingFee: null as number | null,
  deliveryNoteNumber: '',
  notes: '',
  received: {} as Record<number, string>,
})
const filled = ref(false)
const trim = (q: string) => q.replace(/\.00$/, '')

watch(
  order,
  (o) => {
    if (!o) return
    hasReceipt.value = o.profitFinal
    if (!o.profitFinal && !filled.value) {
      form.received = Object.fromEntries(o.items.map((i) => [i.id, trim(i.qty)]))
      filled.value = true
    }
  },
  { immediate: true },
)
watch(
  receipt,
  (r) => {
    if (!r || filled.value) return
    Object.assign(form, {
      date: r.date,
      receiverName: r.receiverName,
      unloadingFee: r.unloadingFee,
      deliveryNoteNumber: r.deliveryNoteNumber ?? '',
      notes: r.notes ?? '',
      received: Object.fromEntries(r.items.map((i) => [i.doItemId, trim(i.qtyReceived)])),
    })
    filled.value = true
  },
  { immediate: true },
)

const shortages = computed(() =>
  (order.value?.items ?? []).filter((i) => {
    const got = Number((form.received[i.id] ?? '').replace(',', '.'))
    return !Number.isNaN(got) && got < Number(i.qty)
  }),
)

const { saveReceipt } = useOrderMutations()
const { busy, error, run } = useSubmit()

async function submit() {
  const saved = await run(
    () =>
      saveReceipt.mutateAsync({
        id: props.id,
        input: {
          date: form.date,
          receiverName: form.receiverName,
          unloadingFee: form.unloadingFee ?? 0,
          deliveryNoteNumber: form.deliveryNoteNumber || null,
          notes: form.notes || null,
          items: Object.entries(form.received).map(([doItemId, qtyReceived]) => ({
            doItemId: Number(doItemId),
            qtyReceived: qtyReceived || '0',
          })),
        },
      }),
    'Penerimaan disimpan',
  )
  if (saved) {
    hasReceipt.value = true
    await refetch()
  }
}
</script>

<template>
  <PageHeader
    title="Catat penerimaan"
    :subtitle="order ? `${order.number} · ${order.customer.name}` : undefined"
    :back="`/orders/${id}`"
  />
  <div class="mx-auto flex max-w-2xl flex-col gap-4 pb-24 lg:pb-0">
    <FormAlert :message="error" />
    <form id="receipt-form" class="flex flex-col gap-4" @submit.prevent="submit">
      <section class="card flex flex-col gap-4 p-4 lg:p-5">
        <div class="grid grid-cols-2 gap-3">
          <AppInput v-model="form.date" type="date" label="Tanggal diterima" required />
          <AppInput v-model="form.deliveryNoteNumber" label="No. surat jalan" placeholder="SJ-…" />
        </div>
        <AppInput
          v-model="form.receiverName"
          label="Nama penerima"
          placeholder="Yang tanda tangan di surat jalan"
          required
        />
      </section>

      <section v-if="order" class="card p-4 lg:p-5">
        <p class="mb-3 text-[13px] font-semibold text-ink/80">Barang diterima</p>
        <ul class="flex flex-col gap-2">
          <li
            v-for="item in order.items"
            :key="item.id"
            class="grid grid-cols-[1fr_10rem] items-center gap-3 rounded-xl bg-bg p-3"
          >
            <div class="min-w-0">
              <p class="truncate font-semibold">{{ item.name }}</p>
              <p class="text-xs text-muted">Dikirim {{ trim(item.qty) }} {{ item.unit }}</p>
            </div>
            <div class="flex items-center gap-2">
              <input
                v-model="form.received[item.id]"
                inputmode="decimal"
                :class="[
                  inputClass,
                  'tabular text-right',
                  shortages.includes(item) && '!border-danger text-danger',
                ]"
                :aria-label="`Jumlah ${item.name} diterima`"
              />
              <span class="w-12 shrink-0 text-xs text-muted">{{ item.unit }}</span>
            </div>
          </li>
        </ul>
        <p v-if="shortages.length" class="mt-2 text-sm font-semibold text-danger">
          {{ shortages.length }} barang kurang dari yang dikirim
        </p>
      </section>

      <section class="card flex flex-col gap-4 p-4 lg:p-5">
        <RupiahInput
          v-model="form.unloadingFee"
          label="Jasa bongkar"
          hint="Upah bongkar yang dibayar ke orang"
        />
        <AppInput v-model="form.notes" label="Catatan" placeholder="Mis. 2 sak sobek" multiline />
      </section>
    </form>

    <section class="card p-4 lg:p-5">
      <p class="mb-3 text-[13px] font-semibold text-ink/80">Foto surat jalan</p>
      <PhotoPicker
        v-if="receipt"
        :photos="receipt.photos"
        :upload-path="`/orders/${id}/receipt/photos`"
        :delete-path="(p) => `/photos/${p}`"
        @changed="refetch()"
      />
      <p v-else class="rounded-xl bg-bg px-4 py-3 text-sm text-muted">
        Simpan penerimaan dulu, lalu foto surat jalan yang sudah ditandatangani.
      </p>
    </section>

    <div
      class="glass above-nav fixed inset-x-3 z-30 flex gap-2 rounded-2xl p-2.5 lg:static lg:border-0 lg:bg-transparent lg:p-0 lg:shadow-none lg:backdrop-blur-none"
    >
      <AppButton type="submit" form="receipt-form" size="lg" block :loading="busy">
        {{ receipt ? 'Simpan' : 'Simpan penerimaan' }}
      </AppButton>
      <AppButton
        v-if="receipt"
        variant="secondary"
        size="lg"
        block
        @click="router.push(`/orders/${id}`)"
      >
        <CircleCheck class="size-5" />Selesai
      </AppButton>
    </div>
  </div>
</template>
