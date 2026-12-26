<script setup lang="ts" generic="T extends string | number | null">
import { ChevronDown } from 'lucide-vue-next'
import { useId } from 'vue'
import FormField from './FormField.vue'
import { inputClass } from './inputClass'

defineProps<{
  label?: string
  error?: string | null
  options: { value: T; label: string }[]
  placeholder?: string
}>()
const model = defineModel<T>()
const id = useId()
</script>

<template>
  <FormField :label="label" :error="error" :for="id">
    <div class="relative">
      <select :id="id" v-model="model" :class="[inputClass, 'appearance-none pr-10']">
        <option v-if="placeholder" :value="null" disabled>{{ placeholder }}</option>
        <option v-for="o in options" :key="String(o.value)" :value="o.value">{{ o.label }}</option>
      </select>
      <ChevronDown
        class="pointer-events-none absolute top-1/2 right-3.5 size-4 -translate-y-1/2 text-muted"
      />
    </div>
  </FormField>
</template>
