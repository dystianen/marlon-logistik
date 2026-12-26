<script setup lang="ts">
import { LoaderCircle } from 'lucide-vue-next'
import { onBeforeUnmount, onMounted, ref, watch } from 'vue'

/** Sits under a list; emits `visible` when scrolled near, so the next page can load. */
const props = defineProps<{ loading: boolean; done: boolean }>()
const emit = defineEmits<{ visible: [] }>()
const el = ref<HTMLElement | null>(null)
let observer: IntersectionObserver | null = null
let inView = false

// The observer only reports changes; if a page loaded and we are still in view,
// ask for the next one ourselves so the list never stalls.
watch(
  () => props.loading,
  (loading) => {
    if (!loading && inView && !props.done) emit('visible')
  },
)

onMounted(() => {
  if (!el.value || typeof IntersectionObserver === 'undefined') return
  observer = new IntersectionObserver(
    (entries) => {
      inView = entries.some((e) => e.isIntersecting)
      if (inView) emit('visible')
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
