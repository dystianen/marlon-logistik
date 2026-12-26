<script setup lang="ts">
import { computed } from 'vue'
import { monthParam } from '@/shared/lib/date'
import type { PeriodState } from '@/shared/lib/filters'
import { inputClass } from './inputClass'
import MonthPicker from './MonthPicker.vue'

/** Period inside a filter sheet: a month, a date range, or all time. */
const model = defineModel<PeriodState>({ required: true })
const mode = computed(() =>
  model.value.month ? 'month' : model.value.from || model.value.to ? 'range' : 'all',
)

function setMode(m: 'month' | 'range' | 'all') {
  if (m === 'month')
    model.value = { month: model.value.month ?? monthParam(new Date()), from: null, to: null }
  if (m === 'range')
    model.value = { month: null, from: model.value.from ?? '', to: model.value.to ?? '' }
  if (m === 'all') model.value = { month: null, from: null, to: null }
}
const month = computed({
  get: () => model.value.month,
  set: (v) => (model.value = { month: v, from: null, to: null }),
})
</script>

<template>
  <div class="flex flex-col gap-2">
    <span class="text-[13px] font-semibold text-ink/80">Periode</span>
    <div class="grid grid-cols-3 rounded-xl bg-bg p-1">
      <button
        v-for="o in [
          { v: 'month', l: 'Bulan' },
          { v: 'range', l: 'Rentang' },
          { v: 'all', l: 'Semua' },
        ] as const"
        :key="o.v"
        type="button"
        class="h-9 rounded-lg text-sm font-semibold transition"
        :class="mode === o.v ? 'bg-surface text-ink shadow-sm' : 'text-muted'"
        @click="setMode(o.v)"
      >
        {{ o.l }}
      </button>
    </div>
    <MonthPicker v-if="mode === 'month'" v-model="month" class="self-start" />
    <div v-else-if="mode === 'range'" class="grid grid-cols-2 gap-2">
      <input
        :value="model.from"
        type="date"
        :class="inputClass"
        aria-label="Dari tanggal"
        @input="model = { ...model, month: null, from: ($event.target as HTMLInputElement).value }"
      />
      <input
        :value="model.to"
        type="date"
        :class="inputClass"
        aria-label="Sampai tanggal"
        @input="model = { ...model, month: null, to: ($event.target as HTMLInputElement).value }"
      />
    </div>
  </div>
</template>
