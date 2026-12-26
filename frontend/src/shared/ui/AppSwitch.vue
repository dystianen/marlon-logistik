<script setup lang="ts">
defineProps<{ label: string; hint?: string }>()
const model = defineModel<boolean>({ required: true })
</script>

<template>
  <label class="flex cursor-pointer items-center justify-between gap-4 rounded-xl bg-bg px-4 py-3">
    <span>
      <span class="block text-sm font-semibold">{{ label }}</span>
      <span v-if="hint" class="block text-xs text-muted">{{ hint }}</span>
    </span>
    <input v-model="model" type="checkbox" class="peer sr-only" />
    <span
      class="relative h-7 w-12 shrink-0 rounded-full bg-line transition peer-checked:bg-primary-700 after:absolute after:top-1 after:left-1 after:size-5 after:rounded-full after:bg-white after:shadow after:transition peer-checked:after:translate-x-5"
    />
  </label>
</template>
