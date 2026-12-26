<script setup lang="ts" generic="T extends { id: number }">
import { ChevronRight } from 'lucide-vue-next'
import Modal from '@/shared/ui/Modal.vue'

/** A list to pick one item from (a DO, a truck…). */
defineProps<{ title: string; items: T[]; empty: string }>()
const open = defineModel<boolean>({ required: true })
const emit = defineEmits<{ pick: [item: T] }>()

/** Emits before closing so the parent still knows why the picker was open. */
function pick(item: T) {
  emit('pick', item)
  open.value = false
}
</script>

<template>
  <Modal v-model="open" :title="title">
    <p v-if="!items.length" class="py-6 text-center text-sm text-muted">{{ empty }}</p>
    <ul v-else class="-mx-2 flex flex-col">
      <li v-for="item in items" :key="item.id">
        <button
          type="button"
          class="flex w-full items-center gap-3 rounded-xl px-2 py-3 text-left hover:bg-bg"
          @click="pick(item)"
        >
          <span class="min-w-0 flex-1"><slot :item="item" /></span>
          <ChevronRight class="size-4 text-muted" />
        </button>
      </li>
    </ul>
  </Modal>
</template>
