<script setup lang="ts">
import { useQueryClient } from '@tanstack/vue-query'
import { computed, reactive, ref, watch } from 'vue'
import type { Maintenance } from '@/shared/api/types'
import { todayIso } from '@/shared/lib/date'
import { useSubmit } from '@/shared/lib/useSubmit'
import AppButton from '@/shared/ui/AppButton.vue'
import AppInput from '@/shared/ui/AppInput.vue'
import FormAlert from '@/shared/ui/FormAlert.vue'
import Modal from '@/shared/ui/Modal.vue'
import PhotoPicker from '@/shared/ui/PhotoPicker.vue'
import RupiahInput from '@/shared/ui/RupiahInput.vue'
import { useVehicle, useVehicleMutations } from './api'
import { useAuth } from '@/features/auth/store'

const auth = useAuth()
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
const qc = useQueryClient()
const { data: vehicle } = useVehicle(() => props.vehicleId)

/** Record being edited: the given item, or the one just created here. */
const savedId = ref<number | null>(null)
const photos = computed(
  () => vehicle.value?.maintenances.find((x) => x.id === savedId.value)?.photos ?? [],
)
/** Staf can still attach photos to a record they may no longer change. */
const locked = computed(() => !!props.item && !auth.canEdit(props.item))
const refresh = () => qc.invalidateQueries({ queryKey: ['vehicles'] })

watch(open, (v) => {
  if (!v) return
  const x = props.item
  savedId.value = x?.id ?? null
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
  const isNew = savedId.value === null
  const saved = await run(
    () =>
      saveMaintenance.mutateAsync({
        vehicleId: props.vehicleId,
        id: savedId.value ?? undefined,
        input: {
          date: form.date,
          description: form.description,
          cost: form.cost ?? 0,
          workshop: form.workshop || null,
          odometer: form.odometer === '' || Number.isNaN(odo) ? null : odo,
        },
      }),
    isNew ? 'Maintenance disimpan. Tambahkan foto nota bila ada.' : 'Maintenance disimpan',
  )
  if (!saved) return
  // A new record stays open so its receipt photos can be attached right away.
  if (isNew) savedId.value = saved.id
  else open.value = false
}
</script>

<template>
  <Modal v-model="open" :title="savedId ? 'Ubah maintenance' : 'Catat maintenance'">
    <form id="maintenance-form" class="flex flex-col gap-4" @submit.prevent="submit">
      <FormAlert :message="error" />
      <p v-if="locked" class="rounded-xl bg-warning-soft px-3 py-2.5 text-xs text-warning">
        Data ini sudah terkunci, jadi hanya Admin yang bisa mengubahnya. Foto nota masih bisa
        ditambahkan.
      </p>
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
      <div class="flex flex-col gap-2">
        <p class="text-sm font-semibold">Foto nota / bukti</p>
        <PhotoPicker
          v-if="savedId"
          :photos="photos"
          :upload-path="`/maintenances/${savedId}/photos`"
          :delete-path="(p) => `/maintenance-photos/${p}`"
          noun="nota"
          @changed="refresh"
        />
        <p v-else class="rounded-xl bg-bg px-3 py-2.5 text-xs text-muted">
          Simpan dulu, lalu foto nota bisa ditambahkan.
        </p>
      </div>
    </form>
    <template #footer>
      <div class="flex gap-2">
        <AppButton
          v-if="(savedId && !item) || locked"
          variant="secondary"
          size="lg"
          class="flex-1"
          @click="open = false"
        >
          Selesai
        </AppButton>
        <AppButton
          v-if="!locked"
          type="submit"
          form="maintenance-form"
          size="lg"
          class="flex-1"
          :loading="busy"
        >
          Simpan
        </AppButton>
      </div>
    </template>
  </Modal>
</template>
