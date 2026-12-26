<script setup lang="ts">
import { CalendarPlus } from 'lucide-vue-next'
import { ref, watch } from 'vue'
import type { Tax, TaxKind } from '@/shared/api/types'
import { formatDate, todayIso } from '@/shared/lib/date'
import { taxKindLabel } from '@/shared/lib/status'
import { useSubmit } from '@/shared/lib/useSubmit'
import AppButton from '@/shared/ui/AppButton.vue'
import AppInput from '@/shared/ui/AppInput.vue'
import FormAlert from '@/shared/ui/FormAlert.vue'
import Modal from '@/shared/ui/Modal.vue'
import RupiahInput from '@/shared/ui/RupiahInput.vue'
import { useVehicleMutations } from './api'

const props = defineProps<{ tax: Tax | null }>()
const open = defineModel<boolean>({ required: true })
const emit = defineEmits<{ next: [preset: { kind: TaxKind; dueDate: string }] }>()

const paidDate = ref(todayIso())
const cost = ref<number | null>(null)
const suggestion = ref<{ kind: TaxKind; dueDate: string } | null>(null)
const { payTax } = useVehicleMutations()
const { busy, error, run } = useSubmit()

watch(open, (v) => {
  if (!v) return
  paidDate.value = todayIso()
  cost.value = props.tax?.cost || null
  suggestion.value = null
  error.value = null
})

async function submit() {
  if (!props.tax) return
  const tax = props.tax
  const res = await run(
    () => payTax.mutateAsync({ id: tax.id, paidDate: paidDate.value, cost: cost.value ?? 0 }),
    'Pajak ditandai lunas',
  )
  if (res) suggestion.value = res.suggestedNext
}

function createNext() {
  if (!suggestion.value) return
  emit('next', suggestion.value)
  open.value = false
}
</script>

<template>
  <Modal v-model="open" :title="suggestion ? 'Pajak sudah dibayar' : 'Bayar pajak'">
    <div v-if="suggestion" class="flex flex-col gap-4">
      <p class="text-[15px] text-ink/80">
        Mau langsung membuat catatan {{ taxKindLabel(suggestion.kind) }} periode berikutnya, jatuh
        tempo <strong>{{ formatDate(suggestion.dueDate) }}</strong>?
      </p>
      <AppButton size="lg" block @click="createNext">
        <CalendarPlus class="size-5" />
        Buat pajak berikutnya
      </AppButton>
      <AppButton variant="ghost" block @click="open = false">Nanti saja</AppButton>
    </div>
    <form v-else id="pay-tax-form" class="flex flex-col gap-4" @submit.prevent="submit">
      <FormAlert :message="error" />
      <p v-if="tax" class="text-sm text-muted">
        {{ taxKindLabel(tax.kind) }} · jatuh tempo {{ formatDate(tax.dueDate) }}
      </p>
      <AppInput v-model="paidDate" type="date" label="Tanggal bayar" required />
      <RupiahInput v-model="cost" label="Biaya" />
    </form>
    <template v-if="!suggestion" #footer>
      <AppButton type="submit" form="pay-tax-form" size="lg" block :loading="busy">
        Tandai lunas
      </AppButton>
    </template>
  </Modal>
</template>
