<script setup lang="ts">
import type { Component } from 'vue'

defineProps<{
  label: string
  value: string
  hint?: string
  icon?: Component
  tone?: 'default' | 'warning' | 'danger'
}>()
</script>

<template>
  <div class="card flex h-full flex-col gap-1 p-3.5 lg:p-4">
    <span
      v-if="icon"
      class="mb-1.5 grid size-8 place-items-center rounded-xl"
      :class="{
        'bg-primary-50 text-primary-700': !tone || tone === 'default',
        'bg-warning-soft text-warning': tone === 'warning',
        'bg-danger-soft text-danger': tone === 'danger',
      }"
    >
      <component :is="icon" class="size-4" />
    </span>
    <span class="tabular text-base leading-tight font-bold sm:text-lg lg:text-xl">{{ value }}</span>
    <span class="text-[11px] leading-snug font-medium text-muted">
      {{ label }}<template v-if="hint"> · {{ hint }}</template>
    </span>
  </div>
</template>
