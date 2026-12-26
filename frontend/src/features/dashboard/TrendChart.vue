<script setup lang="ts">
import { computed } from 'vue'
import { Bar } from 'vue-chartjs'
import { barOptions, type MonthPoint, trendChartData } from '@/shared/lib/charts'

const props = defineProps<{ points: MonthPoint[] }>()
const data = computed(() => trendChartData(props.points))
</script>

<template>
  <div class="h-56 lg:h-64">
    <Bar :data="data" :options="barOptions" />
  </div>
</template>
