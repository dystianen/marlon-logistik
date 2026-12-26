<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { monthParam, todayIso } from '@/shared/lib/date'
import type { PeriodState } from '@/shared/lib/filters'
import { inputClass } from './inputClass'
import MonthPicker from './MonthPicker.vue'

/** Period inside a filter sheet: a month, a date range, or all time. */
const props = withDefaults(defineProps<{ allowAll?: boolean }>(), { allowAll: true })
const model = defineModel<PeriodState>({ required: true })
type Mode = 'month' | 'range' | 'all'
const modeOf = (p: PeriodState): Mode => (p.month ? 'month' : p.from || p.to ? 'range' : 'all')
/** Kept separately so an empty range still shows its date inputs. */
const mode = ref<Mode>(modeOf(model.value))
watch(model, (p) => {
  if (p.month || p.from || p.to || mode.value !== 'range') mode.value = modeOf(p)
})

function setMode(m: Mode) {
  mode.value = m
  if (m === 'month')
    model.value = { month: model.value.month ?? monthParam(new Date()), from: null, to: null }
  if (m === 'range') {
    const today = todayIso()
    model.value = {
      month: null,
      from: model.value.from || `${today.slice(0, 8)}01`,
      to: model.value.to || today,
    }
  }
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
    <div class="grid rounded-xl bg-bg p-1" :class="props.allowAll ? 'grid-cols-3' : 'grid-cols-2'">
      <button
        v-for="o in (
          [
            { v: 'month', l: 'Bulan' },
            { v: 'range', l: 'Rentang' },
            { v: 'all', l: 'Semua' },
          ] as const
        ).filter((x) => props.allowAll || x.v !== 'all')"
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
