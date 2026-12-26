<script setup lang="ts">
import { Check, UserPlus } from 'lucide-vue-next'
import { computed, ref, useId } from 'vue'
import FormField from '@/shared/ui/FormField.vue'
import { inputClass } from '@/shared/ui/inputClass'
import { useCustomers } from './api'

/** Pick an existing customer or type a new name (created when the DO is saved). */
export interface CustomerChoice {
  id: number | null
  name: string
}

defineProps<{ label?: string; error?: string | null }>()
const model = defineModel<CustomerChoice>({ required: true })
const { data } = useCustomers()
const open = ref(false)
const id = useId()

const query = computed(() => model.value.name.trim().toLowerCase())
const matches = computed(() =>
  (data.value ?? [])
    .filter((c) => !query.value || c.name.toLowerCase().includes(query.value))
    .slice(0, 8),
)
const exact = computed(() => (data.value ?? []).find((c) => c.name.toLowerCase() === query.value))

function onInput(e: Event) {
  const name = (e.target as HTMLInputElement).value
  const hit = (data.value ?? []).find((c) => c.name.toLowerCase() === name.trim().toLowerCase())
  model.value = { id: hit?.id ?? null, name }
  open.value = true
}

function choose(c: CustomerChoice) {
  model.value = { ...c }
  open.value = false
}

function onBlur() {
  setTimeout(() => (open.value = false), 150)
}
</script>

<template>
  <FormField :label="label ?? 'Customer'" :error="error" :for="id">
    <div class="relative">
      <input
        :id="id"
        :value="model.name"
        :class="inputClass"
        placeholder="Cari atau ketik nama customer"
        autocomplete="off"
        role="combobox"
        :aria-expanded="open"
        @input="onInput"
        @focus="open = true"
        @blur="onBlur"
      />
      <ul
        v-if="open && (matches.length || (query && !exact))"
        class="absolute inset-x-0 top-full z-20 mt-1 max-h-64 overflow-y-auto rounded-xl border border-line bg-surface py-1 shadow-[var(--shadow-float)]"
      >
        <li v-for="c in matches" :key="c.id">
          <button
            type="button"
            class="flex w-full items-center justify-between px-3.5 py-2.5 text-left text-[15px] hover:bg-primary-50"
            @mousedown.prevent="choose({ id: c.id, name: c.name })"
          >
            {{ c.name }}
            <Check v-if="model.id === c.id" class="size-4 text-primary-700" />
          </button>
        </li>
        <li v-if="query && !exact">
          <button
            type="button"
            class="flex w-full items-center gap-2 px-3.5 py-2.5 text-left text-[15px] font-semibold text-primary-800 hover:bg-primary-50"
            @mousedown.prevent="choose({ id: null, name: model.name.trim() })"
          >
            <UserPlus class="size-4" />
            Tambah «{{ model.name.trim() }}»
          </button>
        </li>
      </ul>
    </div>
  </FormField>
</template>
