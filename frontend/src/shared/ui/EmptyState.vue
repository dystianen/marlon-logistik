<script setup lang="ts">
import type { Component } from 'vue'

defineProps<{ icon: Component; title: string; text?: string }>()
</script>

<template>
  <div class="flex flex-col items-center gap-2 px-6 py-12 text-center">
    <div class="grid size-14 place-items-center rounded-2xl bg-primary-50 text-primary-700">
      <component :is="icon" class="size-7" />
    </div>
    <p class="mt-1 font-semibold">{{ title }}</p>
    <p v-if="text" class="max-w-xs text-sm text-muted">{{ text }}</p>
    <div v-if="$slots.default" class="mt-3"><slot /></div>
  </div>
</template>
