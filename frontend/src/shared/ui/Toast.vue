<script setup lang="ts">
import { CircleAlert, CircleCheck } from 'lucide-vue-next'
import { useToast } from './useToast'

const { items } = useToast()
</script>

<template>
  <div
    class="pointer-events-none fixed inset-x-0 top-4 z-[60] flex flex-col items-center gap-2 px-4 lg:top-auto lg:bottom-6"
  >
    <TransitionGroup
      enter-active-class="transition duration-200"
      enter-from-class="-translate-y-2 opacity-0 lg:translate-y-2"
      leave-active-class="transition duration-150"
      leave-to-class="opacity-0"
    >
      <div
        v-for="t in items"
        :key="t.id"
        class="flex items-center gap-2 rounded-full bg-ink px-4 py-2.5 text-sm font-medium text-white shadow-[var(--shadow-float)]"
      >
        <CircleCheck v-if="t.tone === 'success'" class="size-4 text-primary-200" />
        <CircleAlert v-else class="size-4 text-danger-soft" />
        {{ t.message }}
      </div>
    </TransitionGroup>
  </div>
</template>
