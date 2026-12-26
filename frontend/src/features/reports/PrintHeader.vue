<script setup lang="ts">
import { useSettings } from '@/features/settings/api'
import { formatDate, todayIso } from '@/shared/lib/date'

/** Letterhead shown only when printing. */
defineProps<{ title: string; period: string }>()
const { data } = useSettings()
</script>

<template>
  <div class="print-only mb-4 border-b-2 border-black pb-3">
    <p class="text-lg font-bold">{{ data?.businessName ?? 'Armada' }}</p>
    <p v-if="data?.address" class="text-xs">{{ data.address }}</p>
    <p v-if="data?.phone" class="text-xs">Telp. {{ data.phone }}</p>
    <div class="mt-3 flex items-end justify-between">
      <div>
        <p class="text-base font-bold">{{ title }}</p>
        <p class="text-xs">Periode: {{ period }}</p>
      </div>
      <p class="text-xs">Dicetak {{ formatDate(todayIso()) }}</p>
    </div>
  </div>
</template>
