<script setup lang="ts">
import { ref, watch } from 'vue'
import { monthParam, type PeriodParams } from '@/shared/lib/date'
import { inputClass } from '@/shared/ui/inputClass'
import MonthPicker from '@/shared/ui/MonthPicker.vue'

const model = defineModel<PeriodParams>({ required: true })
const mode = ref<'month' | 'range'>(model.value.month ? 'month' : 'range')
const month = ref<string | null>(model.value.month ?? monthParam(new Date()))
const from = ref(model.value.from ?? '')
const to = ref(model.value.to ?? '')

watch([mode, month, from, to], () => {
  if (mode.value === 'month') model.value = { month: month.value ?? monthParam(new Date()) }
  else if (from.value && to.value) model.value = { from: from.value, to: to.value }
})
</script>

<template>
  <div class="flex flex-wrap items-center gap-2">
    <div class="inline-flex rounded-full bg-surface p-1 shadow-[var(--shadow-card)]">
      <button
        v-for="o in [
          { v: 'month', l: 'Bulanan' },
          { v: 'range', l: 'Rentang' },
        ] as const"
        :key="o.v"
        type="button"
        class="h-8 rounded-full px-3.5 text-sm font-semibold"
        :class="mode === o.v ? 'bg-primary-900 text-white' : 'text-muted'"
        @click="mode = o.v"
      >
        {{ o.l }}
      </button>
    </div>
    <MonthPicker v-if="mode === 'month'" v-model="month" />
    <div v-else class="flex items-center gap-2">
      <input
        v-model="from"
        type="date"
        :class="[inputClass, 'h-10 w-40']"
        aria-label="Dari tanggal"
      />
      <span class="text-muted">–</span>
      <input
        v-model="to"
        type="date"
        :class="[inputClass, 'h-10 w-40']"
        aria-label="Sampai tanggal"
      />
    </div>
  </div>
</template>
