<script setup lang="ts">
import { Moon, Sun } from 'lucide-vue-next'
import { useTheme } from '@/shared/lib/theme'

/** One tap: dark ⇄ light. */
const { theme, toggle } = useTheme()
</script>

<template>
  <button
    type="button"
    class="glass press grid size-10 place-items-center rounded-2xl text-ink hover:bg-bg"
    :aria-label="theme === 'dark' ? 'Ganti ke tampilan terang' : 'Ganti ke tampilan gelap'"
    :title="theme === 'dark' ? 'Tampilan terang' : 'Tampilan gelap'"
    @click="toggle"
  >
    <Sun v-if="theme === 'dark'" class="size-5" />
    <Moon v-else class="size-5" />
  </button>
</template>
