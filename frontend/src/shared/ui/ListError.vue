<script setup lang="ts">
import { CloudOff, RotateCw } from 'lucide-vue-next'
import { computed } from 'vue'
import AppButton from './AppButton.vue'

/** A list that failed to load: say so (never pretend it is empty) and offer a retry. */
const props = defineProps<{ error: unknown }>()
const emit = defineEmits<{ retry: [] }>()
const message = computed(() =>
  props.error instanceof Error && props.error.message ? props.error.message : 'Coba lagi sebentar.',
)
</script>

<template>
  <div class="card reveal flex flex-col items-center gap-2 px-6 py-10 text-center">
    <div class="grid size-14 place-items-center rounded-2xl bg-danger-soft text-danger">
      <CloudOff class="size-7" />
    </div>
    <p class="mt-1 font-semibold">Gagal memuat data</p>
    <p class="max-w-xs text-sm text-muted">{{ message }}</p>
    <AppButton variant="secondary" class="mt-3" @click="emit('retry')">
      <RotateCw class="size-4" />Coba lagi
    </AppButton>
  </div>
</template>
