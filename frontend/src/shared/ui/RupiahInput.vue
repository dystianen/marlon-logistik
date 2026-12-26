<script setup lang="ts">
import { nextTick, ref, useId, watch } from 'vue'
import { groupDigits, parseRupiah } from '@/shared/lib/rupiah'
import FormField from './FormField.vue'
import { inputClass } from './inputClass'

/** Rupiah field: the user types digits, it shows `1.500.000`, the model is a number. */
defineProps<{ label?: string; error?: string | null; hint?: string; placeholder?: string }>()
const model = defineModel<number | null>({ default: null })
const id = useId()

const MAX_DIGITS = 15
const toText = (n: number | null) => (n == null ? '' : groupDigits(String(Math.abs(Math.trunc(n)))))
const text = ref(toText(model.value))

watch(model, (n) => {
  if (parseRupiah(text.value) !== n) text.value = toText(n)
})

function onInput(e: Event) {
  const el = e.target as HTMLInputElement
  const digitsBefore = el.value
    .slice(0, el.selectionStart ?? el.value.length)
    .replace(/\D/g, '').length
  // In id-ID a comma starts the decimals ("1.500.000,00"); rupiah has none, so drop them.
  const digits = el.value
    .split(',')[0]
    .replace(/\D/g, '')
    .replace(/^0+(?=\d)/, '')
    .slice(0, MAX_DIGITS)
  text.value = groupDigits(digits)
  el.value = text.value
  model.value = digits ? Number(digits) : null
  void nextTick(() => {
    if (document.activeElement !== el) return
    let pos = 0
    for (let seen = 0; pos < el.value.length && seen < digitsBefore; pos++) {
      if (/\d/.test(el.value[pos])) seen++
    }
    el.setSelectionRange(pos, pos)
  })
}
</script>

<template>
  <FormField :label="label" :error="error" :hint="hint" :for="id">
    <div class="relative">
      <span
        class="pointer-events-none absolute top-1/2 left-3.5 -translate-y-1/2 text-[15px] text-muted"
      >
        Rp
      </span>
      <input
        :id="id"
        :value="text"
        inputmode="numeric"
        autocomplete="off"
        :placeholder="placeholder ?? '0'"
        :class="[inputClass, 'tabular pl-11']"
        @input="onInput"
      />
    </div>
  </FormField>
</template>
