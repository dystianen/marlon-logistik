<script setup lang="ts">
import { Monitor, Moon, Sun } from 'lucide-vue-next'
import { type ThemeMode, useTheme } from '@/shared/lib/theme'

const { mode, setMode } = useTheme()
const options: { value: ThemeMode; label: string; icon: typeof Sun }[] = [
  { value: 'dark', label: 'Gelap', icon: Moon },
  { value: 'light', label: 'Terang', icon: Sun },
  { value: 'system', label: 'Sistem', icon: Monitor },
]
</script>

<template>
  <section class="card p-4 lg:p-5">
    <h2 class="font-bold">Tampilan</h2>
    <p class="mb-4 text-sm text-muted">
      Berlaku di perangkat ini saja. "Sistem" mengikuti mode gelap/terang HP atau komputer.
    </p>
    <div class="grid grid-cols-3 gap-2">
      <button
        v-for="o in options"
        :key="o.value"
        type="button"
        class="press flex min-w-0 flex-col items-center gap-1.5 rounded-2xl border px-2 py-3 text-sm font-semibold"
        :class="
          mode === o.value
            ? 'border-primary-900 bg-primary-900 text-white'
            : 'border-line bg-bg text-muted hover:text-ink'
        "
        :aria-pressed="mode === o.value"
        @click="setMode(o.value)"
      >
        <component :is="o.icon" class="size-5" />
        {{ o.label }}
      </button>
    </div>
  </section>
</template>
