<script setup lang="ts">
import { useId } from 'vue'
import FormField from './FormField.vue'
import { inputClass } from './inputClass'

defineProps<{
  label?: string
  error?: string | null
  hint?: string
  type?: string
  placeholder?: string
  inputmode?: 'text' | 'decimal' | 'numeric' | 'tel' | 'email'
  required?: boolean
  autocomplete?: string
  multiline?: boolean
}>()
const model = defineModel<string | number | null>({ default: '' })
const id = useId()
</script>

<template>
  <FormField :label="label" :error="error" :hint="hint" :for="id">
    <textarea
      v-if="multiline"
      :id="id"
      v-model="model"
      :placeholder="placeholder"
      rows="3"
      :class="[inputClass, 'h-auto py-3']"
    />
    <input
      v-else
      :id="id"
      v-model="model"
      :type="type ?? 'text'"
      :placeholder="placeholder"
      :inputmode="inputmode"
      :required="required"
      :autocomplete="autocomplete"
      :class="inputClass"
    />
  </FormField>
</template>
