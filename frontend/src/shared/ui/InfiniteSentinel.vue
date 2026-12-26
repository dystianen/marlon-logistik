<script setup lang="ts">
import { LoaderCircle } from 'lucide-vue-next'
import { onBeforeUnmount, onMounted, ref } from 'vue'

/** Sits under a list; emits `visible` when scrolled near, so the next page can load. */
defineProps<{ loading: boolean; done: boolean }>()
const emit = defineEmits<{ visible: [] }>()
const el = ref<HTMLElement | null>(null)
let observer: IntersectionObserver | null = null

onMounted(() => {
  if (!el.value || typeof IntersectionObserver === 'undefined') return
  observer = new IntersectionObserver(
    (entries) => {
      if (entries.some((e) => e.isIntersecting)) emit('visible')
    },
    { rootMargin: '400px 0px' },
  )
  observer.observe(el.value)
})
onBeforeUnmount(() => observer?.disconnect())
</script>

<template>
  <div ref="el" class="flex h-14 items-center justify-center text-sm text-muted">
    <span v-if="loading" class="inline-flex items-center gap-2">
      <LoaderCircle class="size-4 animate-spin" />Memuat…
    </span>
    <span v-else-if="done" class="text-xs">Semua data sudah tampil</span>
  </div>
</template>
