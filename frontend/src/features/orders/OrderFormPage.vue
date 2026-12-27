<script setup lang="ts">
import { computed, reactive, ref, watch } from 'vue'
import { useRouter } from 'vue-router'
import CustomerPicker, { type CustomerChoice } from '@/features/customers/CustomerPicker.vue'
import { useVehicles } from '@/features/vehicles/api'
import type { OrderView } from '@/shared/api/types'
import { todayIso } from '@/shared/lib/date'
import { formatRupiah } from '@/shared/lib/rupiah'
import { useSubmit } from '@/shared/lib/useSubmit'
import AppButton from '@/shared/ui/AppButton.vue'
import AppInput from '@/shared/ui/AppInput.vue'
import AppSelect from '@/shared/ui/AppSelect.vue'
import FormAlert from '@/shared/ui/FormAlert.vue'
import PageHeader from '@/shared/ui/PageHeader.vue'
import RupiahInput from '@/shared/ui/RupiahInput.vue'
import { useOrder, useOrderMutations } from './api'
import ItemsEditor, { type ItemRow } from './ItemsEditor.vue'
import { DEFAULT_UNIT } from './units'
import { validateOrderForm } from './validate'

const props = defineProps<{ id?: number }>()
const router = useRouter()
const editing = computed(() => props.id !== undefined)

const { data: vehicles } = useVehicles()
const { data: existing } = useOrder(
  () => props.id ?? 0,
  () => editing.value,
)

const form = reactive({
  number: '',
  date: todayIso(),
  vehicleId: null as number | null,
  customer: { id: null, name: '' } as CustomerChoice,
  origin: '',
  destination: '',
  items: [{ key: 1, name: '', qty: '', unit: DEFAULT_UNIT }] as ItemRow[],
  price: null as number | null,
  departureCost: null as number | null,
  loadingFee: null as number | null,
  notes: '',
})
const loaded = ref(!editing.value)

function fill(o: OrderView) {
  Object.assign(form, {
    number: o.number,
    date: o.date,
    vehicleId: o.vehicle.id,
    customer: { id: o.customer.id, name: o.customer.name },
    origin: o.origin ?? '',
    destination: o.destination ?? '',
    items: o.items.map((i, k) => ({
      key: k + 1,
      name: i.name,
      qty: i.qty.replace(/\.00$/, ''),
      unit: i.unit,
    })),
    price: o.price,
    departureCost: o.departureCost,
    loadingFee: o.loadingFee,
    notes: o.notes ?? '',
  })
  loaded.value = true
}

watch(
  () => (editing.value ? existing.value : undefined),
  (o) => {
    if (o && !loaded.value) fill(o)
  },
  { immediate: true },
)

const vehicleOptions = computed(() =>
  (vehicles.value ?? [])
    .filter((v) => (v.active && v.category === 'lintas') || v.id === form.vehicleId)
    .map((v) => ({
      value: v.id as number | null,
      label: v.kind ? `${v.plate} · ${v.kind}` : v.plate,
    })),
)
watch(vehicleOptions, (opts) => {
  if (!editing.value && form.vehicleId === null && opts.length === 1) form.vehicleId = opts[0].value
})

const estimate = computed(
  () =>
    (form.price ?? 0) -
    (form.departureCost ?? 0) -
    (form.loadingFee ?? 0) -
    (existing.value?.unloadingFee ?? 0),
)

const { save } = useOrderMutations()
const { busy, error, run } = useSubmit()

async function submit() {
  const problem = validateOrderForm({
    vehicleId: form.vehicleId,
    customerName: form.customer.name,
    price: form.price,
  })
  if (problem || form.vehicleId === null) {
    error.value = problem
    return
  }
  const input = {
    number: form.number.trim() || null,
    date: form.date,
    vehicleId: form.vehicleId,
    customerId: form.customer.id,
    customerName: form.customer.id ? null : form.customer.name.trim(),
    origin: form.origin || null,
    destination: form.destination || null,
    items: form.items.map(({ name, qty, unit }) => ({ name, qty, unit })),
    price: form.price ?? 0,
    departureCost: form.departureCost ?? 0,
    loadingFee: form.loadingFee ?? 0,
    notes: form.notes || null,
  }
  const saved = await run(
    () => save.mutateAsync({ id: props.id, input }),
    editing.value ? 'DO diperbarui' : 'DO dibuat',
  )
  if (saved) await router.replace(`/orders/${saved.id}`)
}
</script>

<template>
  <PageHeader
    :title="editing ? `Ubah ${existing?.number ?? 'DO'}` : 'DO baru'"
    :back="editing ? `/orders/${id}` : '/orders'"
  />
  <form
    class="grid grid-cols-1 gap-4 pb-24 lg:grid-cols-[1fr_20rem] lg:items-start lg:pb-0 [&>*]:min-w-0"
    @submit.prevent="submit"
  >
    <div class="flex flex-col gap-4">
      <FormAlert :message="error" />
      <section class="card flex flex-col gap-4 p-4 lg:p-5">
        <div class="grid grid-cols-2 gap-3">
          <AppInput v-model="form.number" label="Nomor DO" placeholder="Otomatis" />
          <AppInput v-model="form.date" type="date" label="Tanggal" required />
        </div>
        <AppSelect
          v-model="form.vehicleId"
          label="Truk"
          :options="vehicleOptions"
          placeholder="Pilih truk"
        />
        <CustomerPicker v-model="form.customer" />
        <div class="grid grid-cols-2 gap-3">
          <AppInput v-model="form.origin" label="Asal" placeholder="Gresik" />
          <AppInput v-model="form.destination" label="Tujuan" placeholder="Surabaya" />
        </div>
      </section>
      <section class="card p-4 lg:p-5">
        <ItemsEditor v-model="form.items" />
      </section>
      <section class="card flex flex-col gap-4 p-4 lg:p-5">
        <RupiahInput v-model="form.price" label="Harga ke customer" />
        <div class="grid grid-cols-2 gap-3">
          <RupiahInput
            v-model="form.departureCost"
            label="Modal berangkat"
            hint="Uang jalan, solar"
          />
          <RupiahInput v-model="form.loadingFee" label="Jasa muat" />
        </div>
        <AppInput v-model="form.notes" label="Catatan" multiline />
      </section>
    </div>

    <aside class="flex flex-col gap-3 lg:sticky lg:top-8">
      <div class="hero p-5">
        <p class="text-xs font-semibold tracking-wider text-white/60 uppercase">Perkiraan laba</p>
        <p class="tabular mt-1 text-3xl font-bold">{{ formatRupiah(estimate) }}</p>
        <dl class="mt-4 grid grid-cols-2 gap-y-1.5 text-sm">
          <dt class="text-white/60">Harga</dt>
          <dd class="tabular text-right">{{ formatRupiah(form.price ?? 0) }}</dd>
          <dt class="text-white/60">Modal</dt>
          <dd class="tabular text-right">−{{ formatRupiah(form.departureCost ?? 0) }}</dd>
          <dt class="text-white/60">Jasa muat</dt>
          <dd class="tabular text-right">−{{ formatRupiah(form.loadingFee ?? 0) }}</dd>
          <template v-if="existing?.profitFinal">
            <dt class="text-white/60">Jasa bongkar</dt>
            <dd class="tabular text-right">−{{ formatRupiah(existing.unloadingFee) }}</dd>
          </template>
        </dl>
        <p v-if="!existing?.profitFinal" class="mt-3 text-xs text-white/60">
          Jasa bongkar dicatat saat penerimaan.
        </p>
      </div>
      <div
        class="glass above-nav fixed inset-x-3 z-30 rounded-2xl p-2.5 lg:static lg:border-0 lg:bg-transparent lg:p-0 lg:shadow-none lg:backdrop-blur-none"
      >
        <AppButton type="submit" size="lg" block :loading="busy">
          {{ editing ? 'Simpan perubahan' : 'Simpan DO' }}
        </AppButton>
      </div>
    </aside>
  </form>
</template>
