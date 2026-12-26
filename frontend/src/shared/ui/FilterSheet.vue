<script setup lang="ts" generic="T extends object">
import { reactive, watch } from 'vue'
import AppButton from './AppButton.vue'
import Modal from './Modal.vue'

/**
 * Bottom sheet for list filters. Edits a draft copy; nothing changes until
 * "Terapkan" (or "Reset", which applies `defaults`).
 */
const props = withDefaults(defineProps<{ value: T; defaults: T; title?: string }>(), {
  title: 'Filter',
})
const open = defineModel<boolean>('open', { required: true })
const emit = defineEmits<{ apply: [value: T] }>()
defineSlots<{ default(props: { draft: T }): unknown }>()

const draft = reactive({ ...props.value }) as T

watch(
  open,
  (v) => {
    if (v) Object.assign(draft, props.value)
  },
  { immediate: true },
)

function apply(v: T) {
  emit('apply', { ...v })
  open.value = false
}
</script>

<template>
  <Modal v-model="open" :title="title">
    <div class="flex flex-col gap-5">
      <slot :draft="draft as T" />
    </div>
    <template #footer>
      <div class="flex gap-2">
        <AppButton variant="secondary" block @click="apply(defaults)">Reset</AppButton>
        <AppButton block @click="apply(draft as T)">Terapkan</AppButton>
      </div>
    </template>
  </Modal>
</template>
