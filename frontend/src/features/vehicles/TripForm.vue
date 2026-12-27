<script setup lang="ts">
import { reactive, watch } from 'vue'
import type { Trip } from '@/shared/api/types'
import { todayIso } from '@/shared/lib/date'
import { useSubmit } from '@/shared/lib/useSubmit'
import AppButton from '@/shared/ui/AppButton.vue'
import AppInput from '@/shared/ui/AppInput.vue'
import FormAlert from '@/shared/ui/FormAlert.vue'
import Modal from '@/shared/ui/Modal.vue'
import RupiahInput from '@/shared/ui/RupiahInput.vue'
import { useVehicleMutations } from './api'

/** Uang jalan of an operational vehicle: date, destination, amount. */
const props = defineProps<{ vehicleId: number; item?: Trip | null }>()
const open = defineModel<boolean>({ required: true })

const form = reactive({
  date: todayIso(),
  destination: '',
  amount: null as number | null,
  notes: '',
})
const { saveTrip } = useVehicleMutations()
const { busy, error, run } = useSubmit()

watch(open, (v) => {
  if (!v) return
  const x = props.item
  Object.assign(form, {
    date: x?.date ?? todayIso(),
    destination: x?.destination ?? '',
    amount: x?.amount ?? null,
    notes: x?.notes ?? '',
  })
  error.value = null
})

async function submit() {
  const saved = await run(
    () =>
      saveTrip.mutateAsync({
        vehicleId: props.vehicleId,
        id: props.item?.id,
        input: {
          date: form.date,
          destination: form.destination,
          amount: form.amount ?? 0,
          notes: form.notes || null,
        },
      }),
    'Uang jalan disimpan',
  )
  if (saved) open.value = false
}
</script>

<template>
  <Modal v-model="open" :title="item ? 'Ubah uang jalan' : 'Catat uang jalan'">
    <form id="trip-form" class="flex flex-col gap-4" @submit.prevent="submit">
      <FormAlert :message="error" />
      <AppInput v-model="form.date" type="date" label="Tanggal" required />
      <AppInput v-model="form.destination" label="Tujuan" placeholder="Gresik" required />
      <RupiahInput v-model="form.amount" label="Uang jalan" />
      <AppInput v-model="form.notes" label="Catatan" placeholder="Opsional" />
    </form>
    <template #footer>
      <AppButton type="submit" form="trip-form" size="lg" block :loading="busy"> Simpan </AppButton>
    </template>
  </Modal>
</template>
