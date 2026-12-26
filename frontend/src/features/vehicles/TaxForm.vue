<script setup lang="ts">
import { reactive, watch } from 'vue'
import type { Tax, TaxKind } from '@/shared/api/types'
import { TAX_KINDS } from '@/shared/lib/status'
import { useSubmit } from '@/shared/lib/useSubmit'
import AppButton from '@/shared/ui/AppButton.vue'
import AppInput from '@/shared/ui/AppInput.vue'
import AppSelect from '@/shared/ui/AppSelect.vue'
import FormAlert from '@/shared/ui/FormAlert.vue'
import Modal from '@/shared/ui/Modal.vue'
import RupiahInput from '@/shared/ui/RupiahInput.vue'
import { useVehicleMutations } from './api'

const props = defineProps<{
  vehicleId: number
  item?: Tax | null
  /** Prefill for a new tax (e.g. the next period). */
  preset?: { kind: TaxKind; dueDate: string } | null
}>()
const open = defineModel<boolean>({ required: true })

const form = reactive({
  kind: 'stnk_tahunan' as TaxKind,
  dueDate: '',
  paidDate: '',
  cost: null as number | null,
})
const { saveTax } = useVehicleMutations()
const { busy, error, run } = useSubmit()

watch(open, (v) => {
  if (!v) return
  const x = props.item
  Object.assign(form, {
    kind: x?.kind ?? props.preset?.kind ?? 'stnk_tahunan',
    dueDate: x?.dueDate ?? props.preset?.dueDate ?? '',
    paidDate: x?.paidDate ?? '',
    cost: x?.cost ?? null,
  })
  error.value = null
})

async function submit() {
  const ok = await run(
    () =>
      saveTax.mutateAsync({
        vehicleId: props.vehicleId,
        id: props.item?.id,
        input: {
          kind: form.kind,
          dueDate: form.dueDate,
          paidDate: form.paidDate || null,
          cost: form.cost ?? 0,
        },
      }),
    'Pajak disimpan',
  )
  if (ok) open.value = false
}
</script>

<template>
  <Modal v-model="open" :title="item ? 'Ubah pajak' : 'Tambah pajak'">
    <form id="tax-form" class="flex flex-col gap-4" @submit.prevent="submit">
      <FormAlert :message="error" />
      <AppSelect v-model="form.kind" label="Jenis" :options="TAX_KINDS" />
      <AppInput v-model="form.dueDate" type="date" label="Jatuh tempo" required />
      <div class="grid grid-cols-2 gap-3">
        <AppInput v-model="form.paidDate" type="date" label="Tanggal bayar" hint="Kosong = belum" />
        <RupiahInput v-model="form.cost" label="Biaya" />
      </div>
    </form>
    <template #footer>
      <AppButton type="submit" form="tax-form" size="lg" block :loading="busy">Simpan</AppButton>
    </template>
  </Modal>
</template>
