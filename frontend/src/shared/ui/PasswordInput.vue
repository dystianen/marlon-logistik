<script setup lang="ts">
import { Eye, EyeOff } from 'lucide-vue-next'
import { ref, useId } from 'vue'
import FormField from './FormField.vue'
import { inputClass } from './inputClass'

/** Password field with a show/hide toggle. */
defineProps<{
  label?: string
  hint?: string
  placeholder?: string
  required?: boolean
  autocomplete?: 'current-password' | 'new-password'
  minlength?: number
}>()
const model = defineModel<string>({ default: '' })
const shown = ref(false)
const id = useId()
</script>

<template>
  <FormField :label="label" :hint="hint" :for="id">
    <div class="relative">
      <input
        :id="id"
        v-model="model"
        :type="shown ? 'text' : 'password'"
        :placeholder="placeholder"
        :required="required"
        :autocomplete="autocomplete"
        :minlength="minlength"
        autocapitalize="off"
        spellcheck="false"
        :class="[inputClass, 'pr-12']"
      />
      <button
        type="button"
        class="absolute inset-y-0 right-0 grid w-12 place-items-center rounded-r-xl text-muted hover:text-ink focus-visible:text-ink focus-visible:outline-none"
        :aria-label="shown ? 'Sembunyikan password' : 'Tampilkan password'"
        :aria-pressed="shown"
        @click="shown = !shown"
      >
        <EyeOff v-if="shown" class="size-5" />
        <Eye v-else class="size-5" />
      </button>
    </div>
  </FormField>
</template>
