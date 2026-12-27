<script setup lang="ts">
import { computed } from 'vue'
import { Bar } from 'vue-chartjs'
import {
  barOptionsFor,
  type MonthPoint,
  trendChartData,
  useChartPalette,
} from '@/shared/lib/charts'

const props = defineProps<{ points: MonthPoint[] }>()
const palette = useChartPalette()
const data = computed(() => trendChartData(props.points, palette.value))
const options = computed(() => barOptionsFor(palette.value))
</script>

<template>
  <div class="h-56 lg:h-64">
    <Bar :data="data" :options="options" />
  </div>
</template>
