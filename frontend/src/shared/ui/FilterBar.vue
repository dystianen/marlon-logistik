<script setup lang="ts">
import { CalendarDays, Search, SlidersHorizontal, X } from 'lucide-vue-next'
import { inputClass } from './inputClass'

/** Search + Filter button, then the period and active-filter chips. */
defineProps<{
  count: number
  period: string
  chips: { key: string; label: string }[]
  searchPlaceholder?: string
}>()
const search = defineModel<string>('search')
const emit = defineEmits<{ open: []; remove: [key: string] }>()
</script>

<template>
  <div class="mb-4 flex flex-col gap-2.5">
    <div class="flex gap-2">
      <div v-if="search !== undefined" class="relative flex-1">
        <Search
          class="pointer-events-none absolute top-1/2 left-3.5 size-4 -translate-y-1/2 text-muted"
        />
        <input
          v-model="search"
          type="search"
          :class="[inputClass, 'h-11 rounded-full pl-10']"
          :placeholder="searchPlaceholder ?? 'Cari'"
        />
      </div>
      <button
        type="button"
        class="press relative inline-flex h-11 shrink-0 items-center gap-2 rounded-full border border-line bg-surface px-4 text-sm font-semibold"
        :class="search === undefined && 'flex-1 justify-center sm:flex-none'"
        @click="emit('open')"
      >
        <SlidersHorizontal class="size-4" />
        Filter
        <span
          v-if="count"
          class="grid size-5 place-items-center rounded-full bg-primary-900 text-[11px] text-white"
        >
          {{ count }}
        </span>
      </button>
    </div>
    <div class="-mx-4 flex gap-2 overflow-x-auto px-4 pb-0.5 sm:mx-0 sm:flex-wrap sm:px-0">
      <button
        type="button"
        class="press inline-flex h-8 shrink-0 items-center gap-1.5 rounded-full bg-primary-50 px-3 text-xs font-semibold text-primary-900"
        @click="emit('open')"
      >
        <CalendarDays class="size-3.5" />{{ period }}
      </button>
      <TransitionGroup name="chip">
        <button
          v-for="c in chips"
          :key="c.key"
          type="button"
          class="press inline-flex h-8 shrink-0 items-center gap-1 rounded-full border border-line bg-surface pr-2 pl-3 text-xs font-semibold"
          :aria-label="`Hapus filter ${c.label}`"
          @click="emit('remove', c.key)"
        >
          {{ c.label }}<X class="size-3.5 text-muted" />
        </button>
      </TransitionGroup>
    </div>
  </div>
</template>
