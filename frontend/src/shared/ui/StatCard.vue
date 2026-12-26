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
  <div class="card flex flex-col gap-2 p-4">
    <div class="flex items-center justify-between">
      <span class="text-xs font-semibold text-muted">{{ label }}</span>
      <span
        v-if="icon"
        class="grid size-8 place-items-center rounded-xl"
        :class="{
          'bg-primary-50 text-primary-700': !tone || tone === 'default',
          'bg-warning-soft text-warning': tone === 'warning',
          'bg-danger-soft text-danger': tone === 'danger',
        }"
      >
        <component :is="icon" class="size-4" />
      </span>
    </div>
    <span class="tabular text-xl leading-tight font-bold">{{ value }}</span>
    <span v-if="hint" class="text-xs text-muted">{{ hint }}</span>
  </div>
</template>
