<script setup lang="ts">
import AppButton from './AppButton.vue'
import Modal from './Modal.vue'

defineProps<{ title: string; message: string; confirmLabel?: string; loading?: boolean }>()
const open = defineModel<boolean>({ required: true })
const emit = defineEmits<{ confirm: [] }>()
</script>

<template>
  <Modal v-model="open" :title="title">
    <p class="text-[15px] text-ink/80">{{ message }}</p>
    <template #footer>
      <div class="flex gap-2">
        <AppButton variant="secondary" block @click="open = false">Batal</AppButton>
        <AppButton variant="danger" block :loading="loading" @click="emit('confirm')">
          {{ confirmLabel ?? 'Hapus' }}
        </AppButton>
      </div>
    </template>
  </Modal>
</template>
