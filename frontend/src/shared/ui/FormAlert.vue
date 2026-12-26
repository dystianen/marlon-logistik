<script setup lang="ts">
import { CircleAlert } from 'lucide-vue-next'

defineProps<{ message: string | null | undefined }>()
</script>

<template>
  <div
    v-if="message"
    role="alert"
    class="flex items-start gap-2 rounded-xl bg-danger-soft px-3.5 py-3 text-sm font-medium text-danger"
  >
    <CircleAlert class="mt-0.5 size-4 shrink-0" />
    <span>{{ message }}</span>
  </div>
</template>
