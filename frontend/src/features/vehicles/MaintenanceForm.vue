<script setup lang="ts">
import { reactive, watch } from 'vue'
import type { Maintenance } from '@/shared/api/types'
import { todayIso } from '@/shared/lib/date'
import { useSubmit } from '@/shared/lib/useSubmit'
import AppButton from '@/shared/ui/AppButton.vue'
import AppInput from '@/shared/ui/AppInput.vue'
import FormAlert from '@/shared/ui/FormAlert.vue'
import Modal from '@/shared/ui/Modal.vue'
import RupiahInput from '@/shared/ui/RupiahInput.vue'
import { useVehicleMutations } from './api'

const props = defineProps<{ vehicleId: number; item?: Maintenance | null }>()
const open = defineModel<boolean>({ required: true })

const form = reactive({
  date: todayIso(),
  description: '',
  cost: null as number | null,
  workshop: '',
  odometer: '' as string | number,
})
const { saveMaintenance } = useVehicleMutations()
const { busy, error, run } = useSubmit()

watch(open, (v) => {
  if (!v) return
  const x = props.item
  Object.assign(form, {
    date: x?.date ?? todayIso(),
    description: x?.description ?? '',
    cost: x?.cost ?? null,
    workshop: x?.workshop ?? '',
    odometer: x?.odometer ?? '',
  })
  error.value = null
})

async function submit() {
  const odo = Number(form.odometer)
  const ok = await run(
    () =>
      saveMaintenance.mutateAsync({
        vehicleId: props.vehicleId,
        id: props.item?.id,
        input: {
          date: form.date,
          description: form.description,
          cost: form.cost ?? 0,
          workshop: form.workshop || null,
          odometer: form.odometer === '' || Number.isNaN(odo) ? null : odo,
        },
      }),
    'Maintenance disimpan',
  )
  if (ok) open.value = false
}
</script>

<template>
  <Modal v-model="open" :title="item ? 'Ubah maintenance' : 'Catat maintenance'">
    <form id="maintenance-form" class="flex flex-col gap-4" @submit.prevent="submit">
      <FormAlert :message="error" />
      <AppInput v-model="form.date" type="date" label="Tanggal" required />
      <AppInput
        v-model="form.description"
        label="Keterangan"
        placeholder="Ganti oli + filter"
        required
      />
      <RupiahInput v-model="form.cost" label="Biaya" />
      <div class="grid grid-cols-2 gap-3">
        <AppInput v-model="form.workshop" label="Bengkel" placeholder="Opsional" />
        <AppInput v-model="form.odometer" label="Odometer (km)" inputmode="numeric" />
      </div>
    </form>
    <template #footer>
      <AppButton type="submit" form="maintenance-form" size="lg" block :loading="busy">
        Simpan
      </AppButton>
    </template>
  </Modal>
</template>
