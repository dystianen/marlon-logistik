<script setup lang="ts">
import { ref, watch } from 'vue'
import { useSubmit } from '@/shared/lib/useSubmit'
import AppButton from '@/shared/ui/AppButton.vue'
import AppInput from '@/shared/ui/AppInput.vue'
import FormAlert from '@/shared/ui/FormAlert.vue'
import Modal from '@/shared/ui/Modal.vue'
import { useOrderMutations } from './api'

const props = defineProps<{ orderId: number }>()
const open = defineModel<boolean>({ required: true })
const reason = ref('')
const { cancel } = useOrderMutations()
const { busy, error, run } = useSubmit()

watch(open, (v) => {
  if (v) {
    reason.value = ''
    error.value = null
  }
})

async function submit() {
  const ok = await run(
    () => cancel.mutateAsync({ id: props.orderId, reason: reason.value }),
    'DO dibatalkan',
  )
  if (ok) open.value = false
}
</script>

<template>
  <Modal v-model="open" title="Batalkan DO">
    <form id="cancel-form" class="flex flex-col gap-4" @submit.prevent="submit">
      <FormAlert :message="error" />
      <p class="text-sm text-muted">
        Harga DO yang batal tidak dihitung sebagai pendapatan. Modal berangkat dan jasa muat tetap
        dihitung sebagai biaya. Kalau uangnya belum keluar, ubah dulu jadi 0.
      </p>
      <AppInput
        v-model="reason"
        label="Alasan"
        placeholder="Customer membatalkan"
        multiline
        required
      />
    </form>
    <template #footer>
      <AppButton type="submit" form="cancel-form" variant="danger" size="lg" block :loading="busy">
        Batalkan DO
      </AppButton>
    </template>
  </Modal>
</template>
