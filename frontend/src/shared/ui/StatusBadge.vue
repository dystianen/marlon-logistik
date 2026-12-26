<script setup lang="ts">
import type { Tone } from '@/shared/lib/status'

defineProps<{ tone: Tone; label: string }>()
</script>

<template>
  <span
    class="inline-flex h-6 items-center rounded-full px-2.5 text-xs font-semibold whitespace-nowrap"
    :class="{
      'bg-bg text-muted': tone === 'neutral',
      'bg-info-soft text-info': tone === 'info',
      'bg-primary-100 text-primary-900': tone === 'primary',
      'bg-success-soft text-success': tone === 'success',
      'bg-warning-soft text-warning': tone === 'warning',
      'bg-danger-soft text-danger': tone === 'danger',
    }"
  >
    {{ label }}
  </span>
</template>
