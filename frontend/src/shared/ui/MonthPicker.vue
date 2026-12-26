<script setup lang="ts">
import { ChevronLeft, ChevronRight } from 'lucide-vue-next'
import { monthLabel, shiftMonth } from '@/shared/lib/date'

/** `"2026-12"` with previous/next buttons; `null` means all time when `allowAll`. */
defineProps<{ allowAll?: boolean }>()
const model = defineModel<string | null>({ required: true })
const thisMonth = () => {
  const d = new Date()
  return `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, '0')}`
}
</script>

<template>
  <div
    class="inline-flex h-10 items-center rounded-full bg-surface p-1 shadow-[var(--shadow-card)]"
  >
    <button
      type="button"
      class="grid size-8 place-items-center rounded-full text-muted hover:bg-bg disabled:opacity-30"
      :disabled="model === null"
      aria-label="Bulan sebelumnya"
      @click="model = shiftMonth(model ?? thisMonth(), -1)"
    >
      <ChevronLeft class="size-4" />
    </button>
    <button
      type="button"
      class="min-w-32 px-2 text-sm font-semibold"
      :title="allowAll ? 'Ketuk untuk semua waktu / bulan ini' : undefined"
      @click="allowAll && (model = model === null ? thisMonth() : null)"
    >
      {{ model === null ? 'Semua waktu' : monthLabel(model) }}
    </button>
    <button
      type="button"
      class="grid size-8 place-items-center rounded-full text-muted hover:bg-bg disabled:opacity-30"
      :disabled="model === null"
      aria-label="Bulan berikutnya"
      @click="model = shiftMonth(model ?? thisMonth(), 1)"
    >
      <ChevronRight class="size-4" />
    </button>
  </div>
</template>
