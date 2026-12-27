<script setup lang="ts">
import { reactive, watch } from 'vue'
import type { Vehicle, VehicleCategory } from '@/shared/api/types'
import { VEHICLE_CATEGORIES } from '@/shared/lib/status'
import { useSubmit } from '@/shared/lib/useSubmit'
import AppButton from '@/shared/ui/AppButton.vue'
import AppInput from '@/shared/ui/AppInput.vue'
import AppSwitch from '@/shared/ui/AppSwitch.vue'
import ChoiceChips from '@/shared/ui/ChoiceChips.vue'
import FormAlert from '@/shared/ui/FormAlert.vue'
import Modal from '@/shared/ui/Modal.vue'
import { useVehicleMutations } from './api'

const props = defineProps<{ vehicle?: Vehicle | null }>()
const open = defineModel<boolean>({ required: true })
const emit = defineEmits<{ saved: [v: Vehicle] }>()

const form = reactive({
  plate: '',
  kind: '',
  year: '' as string | number,
  notes: '',
  active: true,
  category: 'lintas' as VehicleCategory | null,
})
const { save } = useVehicleMutations()
const { busy, error, run } = useSubmit()

watch(open, (v) => {
  if (!v) return
  const x = props.vehicle
  Object.assign(form, {
    plate: x?.plate ?? '',
    kind: x?.kind ?? '',
    year: x?.year ?? '',
    notes: x?.notes ?? '',
    active: x?.active ?? true,
    category: x?.category ?? 'lintas',
  })
  error.value = null
})

async function submit() {
  const year = Number(form.year)
  const saved = await run(
    () =>
      save.mutateAsync({
        id: props.vehicle?.id,
        input: {
          plate: form.plate,
          kind: form.kind || null,
          year: form.year === '' || Number.isNaN(year) ? null : year,
          notes: form.notes || null,
          active: form.active,
          category: form.category ?? 'lintas',
        },
      }),
    props.vehicle ? 'Truk diperbarui' : 'Truk ditambahkan',
  )
  if (saved) {
    open.value = false
    emit('saved', saved)
  }
}
</script>

<template>
  <Modal v-model="open" :title="vehicle ? 'Ubah truk' : 'Tambah truk'">
    <form id="vehicle-form" class="flex flex-col gap-4" @submit.prevent="submit">
      <FormAlert :message="error" />
      <AppInput v-model="form.plate" label="Plat nomor" placeholder="B 1234 XY" required />
      <div>
        <ChoiceChips
          v-model="form.category"
          label="Tipe armada"
          :options="VEHICLE_CATEGORIES.map((c) => ({ ...c }))"
        />
        <p class="mt-1.5 text-xs text-muted">
          {{
            form.category === 'operasional'
              ? 'Untuk keperluan operasional, tidak dipakai di DO. Biayanya tetap tercatat.'
              : 'Truk pengangkut yang dipakai di DO.'
          }}
        </p>
      </div>
      <div class="grid grid-cols-2 gap-3">
        <AppInput v-model="form.kind" label="Jenis / merk" placeholder="Fuso, Hino…" />
        <AppInput v-model="form.year" label="Tahun" inputmode="numeric" placeholder="2019" />
      </div>
      <AppInput v-model="form.notes" label="Catatan" multiline />
      <AppSwitch
        v-if="vehicle"
        v-model="form.active"
        label="Truk aktif"
        hint="Truk nonaktif tidak muncul di pilihan DO baru."
      />
    </form>
    <template #footer>
      <AppButton type="submit" form="vehicle-form" size="lg" block :loading="busy"
        >Simpan</AppButton
      >
    </template>
  </Modal>
</template>
