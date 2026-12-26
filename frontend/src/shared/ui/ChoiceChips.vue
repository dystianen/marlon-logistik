<script setup lang="ts" generic="V extends string | number">
/** Single choice shown as pills; tapping the selected one clears it. */
defineProps<{ label?: string; options: { value: V; label: string }[] }>()
const model = defineModel<V | null>({ required: true })
</script>

<template>
  <div class="flex flex-col gap-2">
    <span v-if="label" class="text-[13px] font-semibold text-ink/80">{{ label }}</span>
    <div class="flex flex-wrap gap-2">
      <button
        v-for="o in options"
        :key="String(o.value)"
        type="button"
        class="press h-9 rounded-full border px-3.5 text-sm font-medium transition"
        :class="
          model === o.value
            ? 'border-primary-900 bg-primary-900 text-white'
            : 'border-line bg-surface text-ink/75 hover:border-primary-200'
        "
        @click="model = model === o.value ? null : o.value"
      >
        {{ o.label }}
      </button>
    </div>
  </div>
</template>
