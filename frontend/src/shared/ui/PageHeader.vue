<script setup lang="ts">
import { ArrowLeft } from 'lucide-vue-next'
import { useRouter } from 'vue-router'

const props = defineProps<{ title: string; subtitle?: string; back?: string }>()
const router = useRouter()

function goBack() {
  if (window.history.state?.back) router.back()
  else if (props.back) void router.push(props.back)
}
</script>

<template>
  <div class="mb-4 flex items-start gap-3 lg:mb-6">
    <button
      v-if="back"
      type="button"
      class="no-print -ml-1 grid size-10 shrink-0 place-items-center rounded-full bg-surface text-ink shadow-[var(--shadow-card)]"
      aria-label="Kembali"
      @click="goBack"
    >
      <ArrowLeft class="size-5" />
    </button>
    <div class="min-w-0 flex-1">
      <h1 class="truncate text-[22px] leading-tight font-bold lg:text-[26px]">{{ title }}</h1>
      <p v-if="subtitle" class="mt-0.5 text-sm text-muted">{{ subtitle }}</p>
    </div>
    <div v-if="$slots.actions" class="no-print flex shrink-0 items-center gap-2">
      <slot name="actions" />
    </div>
  </div>
</template>
