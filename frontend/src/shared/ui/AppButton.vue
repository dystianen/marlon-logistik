<script setup lang="ts">
import { LoaderCircle } from 'lucide-vue-next'

withDefaults(
  defineProps<{
    variant?: 'primary' | 'secondary' | 'ghost' | 'danger'
    size?: 'md' | 'lg' | 'sm'
    type?: 'button' | 'submit'
    loading?: boolean
    disabled?: boolean
    block?: boolean
  }>(),
  { variant: 'primary', size: 'md', type: 'button' },
)
</script>

<template>
  <button
    :type="type"
    :disabled="disabled || loading"
    class="inline-flex items-center justify-center gap-2 rounded-full font-semibold transition active:scale-[0.98] disabled:opacity-50 disabled:active:scale-100"
    :class="[
      block && 'w-full',
      size === 'lg' && 'h-13 px-6 text-base',
      size === 'md' && 'h-11 px-5 text-sm',
      size === 'sm' && 'h-9 px-3.5 text-sm',
      variant === 'primary' && 'bg-primary-900 text-white hover:bg-primary-800',
      variant === 'secondary' && 'bg-primary-100 text-primary-900 hover:bg-primary-200',
      variant === 'ghost' && 'text-primary-900 hover:bg-primary-50',
      variant === 'danger' && 'bg-danger-soft text-danger hover:bg-danger hover:text-white',
    ]"
  >
    <LoaderCircle v-if="loading" class="size-4 animate-spin" />
    <slot />
  </button>
</template>
