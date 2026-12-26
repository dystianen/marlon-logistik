<script setup lang="ts">
import { CalendarDays, ChevronDown } from 'lucide-vue-next'
import { ref } from 'vue'
import { monthParam } from '@/shared/lib/date'
import FilterSheet from '@/shared/ui/FilterSheet.vue'
import PeriodField from '@/shared/ui/PeriodField.vue'
import { useReportPeriod } from './useReportPeriod'

const { period, label, setPeriod } = useReportPeriod()
const open = ref(false)
const defaults = { month: monthParam(new Date()), from: null, to: null }
</script>

<template>
  <button
    type="button"
    class="press inline-flex h-10 items-center gap-2 rounded-full bg-primary-900 px-4 text-sm font-semibold text-white"
    @click="open = true"
  >
    <CalendarDays class="size-4" />{{ label }}<ChevronDown class="size-4 opacity-70" />
  </button>
  <FilterSheet
    v-model:open="open"
    title="Periode laporan"
    :value="period"
    :defaults="defaults"
    @apply="setPeriod"
  >
    <template #default="{ draft }">
      <PeriodField
        :allow-all="false"
        :model-value="draft"
        @update:model-value="(p) => Object.assign(draft, p)"
      />
    </template>
  </FilterSheet>
</template>
