<script setup lang="ts">
import { computed, reactive, watch } from 'vue'
import { useVehicles } from '@/features/vehicles/api'
import type { Expense } from '@/shared/api/types'
import { todayIso } from '@/shared/lib/date'
import { useSubmit } from '@/shared/lib/useSubmit'
import AppButton from '@/shared/ui/AppButton.vue'
import AppInput from '@/shared/ui/AppInput.vue'
import AppSelect from '@/shared/ui/AppSelect.vue'
import FormAlert from '@/shared/ui/FormAlert.vue'
import Modal from '@/shared/ui/Modal.vue'
import RupiahInput from '@/shared/ui/RupiahInput.vue'
import { useCategories, useExpenseMutations } from './api'

const props = defineProps<{ item?: Expense | null }>()
const open = defineModel<boolean>({ required: true })

const { data: categories } = useCategories()
const { data: vehicles } = useVehicles()
const form = reactive({
  date: todayIso(),
  categoryId: null as number | null,
  amount: null as number | null,
  description: '',
  vehicleId: null as number | null,
})
const { save } = useExpenseMutations()
const { busy, error, run } = useSubmit()

const categoryOptions = computed(() =>
  (categories.value ?? []).map((c) => ({ value: c.id as number | null, label: c.name })),
)
const vehicleOptions = computed(() => [
  { value: null as number | null, label: 'Tidak terkait truk' },
  ...(vehicles.value ?? []).map((v) => ({ value: v.id as number | null, label: v.plate })),
])

watch(open, (v) => {
  if (!v) return
  const x = props.item
  Object.assign(form, {
    date: x?.date ?? todayIso(),
    categoryId: x?.category.id ?? categories.value?.[0]?.id ?? null,
    amount: x?.amount ?? null,
    description: x?.description ?? '',
    vehicleId: x?.vehicle?.id ?? null,
  })
  error.value = null
})

async function submit() {
  if (form.categoryId === null) {
    error.value = 'Pilih kategori'
    return
  }
  const categoryId = form.categoryId
  const ok = await run(
    () =>
      save.mutateAsync({
        id: props.item?.id,
        input: {
          date: form.date,
          categoryId,
          amount: form.amount ?? 0,
          description: form.description || null,
          vehicleId: form.vehicleId,
        },
      }),
    'Pengeluaran disimpan',
  )
  if (ok) open.value = false
}
</script>

<template>
  <Modal v-model="open" :title="item ? 'Ubah pengeluaran' : 'Catat pengeluaran'">
    <form id="expense-form" class="flex flex-col gap-4" @submit.prevent="submit">
      <FormAlert :message="error" />
      <RupiahInput v-model="form.amount" label="Jumlah" />
      <div class="grid grid-cols-2 gap-3">
        <AppInput v-model="form.date" type="date" label="Tanggal" required />
        <AppSelect v-model="form.categoryId" label="Kategori" :options="categoryOptions" />
      </div>
      <AppInput v-model="form.description" label="Keterangan" placeholder="Gaji sopir Desember" />
      <AppSelect v-model="form.vehicleId" label="Truk" :options="vehicleOptions" />
    </form>
    <template #footer>
      <AppButton type="submit" form="expense-form" size="lg" block :loading="busy"
        >Simpan</AppButton
      >
    </template>
  </Modal>
</template>
