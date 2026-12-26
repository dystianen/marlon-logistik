<script setup lang="ts">
defineProps<{ label?: string; error?: string | null; hint?: string; for?: string }>()
</script>

<template>
  <div class="flex flex-col gap-1.5">
    <label v-if="label" :for="$props.for" class="text-[13px] font-semibold text-ink/80">
      {{ label }}
    </label>
    <slot />
    <p v-if="error" class="text-xs font-medium text-danger">{{ error }}</p>
    <p v-else-if="hint" class="text-xs text-muted">{{ hint }}</p>
  </div>
</template>
