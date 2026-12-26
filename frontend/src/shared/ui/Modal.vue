<script setup lang="ts">
import { X } from 'lucide-vue-next'
import { onBeforeUnmount, watch } from 'vue'

/** Bottom sheet on phones, centered dialog on larger screens. */
withDefaults(defineProps<{ title: string; wide?: boolean }>(), { wide: false })
const open = defineModel<boolean>({ required: true })

function onKey(e: KeyboardEvent) {
  if (e.key === 'Escape') open.value = false
}
watch(
  open,
  (v) => {
    document.body.style.overflow = v ? 'hidden' : ''
    if (v) window.addEventListener('keydown', onKey)
    else window.removeEventListener('keydown', onKey)
  },
  { immediate: true },
)
onBeforeUnmount(() => {
  document.body.style.overflow = ''
  window.removeEventListener('keydown', onKey)
})
</script>

<template>
  <Teleport to="body">
    <Transition
      enter-active-class="transition duration-200"
      enter-from-class="opacity-0"
      leave-active-class="transition duration-150"
      leave-to-class="opacity-0"
    >
      <div
        v-if="open"
        class="fixed inset-0 z-50 flex items-end justify-center bg-primary-950/40 backdrop-blur-[2px] md:items-center md:p-6"
        @click.self="open = false"
      >
        <div
          role="dialog"
          :aria-label="title"
          class="flex max-h-[92dvh] w-full flex-col rounded-t-[24px] bg-surface shadow-[var(--shadow-float)] md:rounded-[24px]"
          :class="wide ? 'md:max-w-2xl' : 'md:max-w-lg'"
        >
          <div class="flex items-center justify-between gap-3 px-5 pt-4 pb-2">
            <div class="mx-auto h-1 w-10 rounded-full bg-line md:hidden" />
          </div>
          <div class="flex items-center justify-between gap-3 px-5 pb-3">
            <h2 class="text-lg font-bold">{{ title }}</h2>
            <button
              type="button"
              class="grid size-9 place-items-center rounded-full text-muted hover:bg-bg"
              aria-label="Tutup"
              @click="open = false"
            >
              <X class="size-5" />
            </button>
          </div>
          <div class="flex-1 overflow-y-auto px-5 pb-5">
            <slot />
          </div>
          <div v-if="$slots.footer" class="pb-safe border-t border-line px-5 pt-3 pb-4">
            <slot name="footer" />
          </div>
        </div>
      </div>
    </Transition>
  </Teleport>
</template>
