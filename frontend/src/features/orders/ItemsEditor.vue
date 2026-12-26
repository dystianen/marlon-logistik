<script setup lang="ts">
import { Plus, Trash2 } from 'lucide-vue-next'
import { inputClass } from '@/shared/ui/inputClass'

export interface ItemRow {
  key: number
  name: string
  qty: string
  unit: string
}

const items = defineModel<ItemRow[]>({ required: true })
let nextKey = 1_000
/** Suggestions only: any unit can still be typed. */
const UNITS = [
  'box',
  'kg',
  'tonase',
  'kubik',
  'sak',
  'karung',
  'dus',
  'unit',
  'batang',
  'liter',
  'rit',
]

function add() {
  items.value = [
    ...items.value,
    { key: nextKey++, name: '', qty: '', unit: items.value.at(-1)?.unit ?? 'box' },
  ]
}
function remove(key: number) {
  items.value = items.value.filter((i) => i.key !== key)
}
</script>

<template>
  <div class="flex flex-col gap-2">
    <div class="flex items-center justify-between">
      <span class="text-[13px] font-semibold text-ink/80">Daftar barang</span>
      <span class="text-xs text-muted">{{ items.length }} barang</span>
    </div>
    <div
      v-for="(item, i) in items"
      :key="item.key"
      class="grid grid-cols-[1fr_auto] gap-2 rounded-2xl bg-bg p-2.5 sm:grid-cols-[1fr_7rem_7rem_auto]"
    >
      <input
        v-model="item.name"
        :class="[inputClass, 'col-span-2 sm:col-span-1']"
        :placeholder="`Barang ${i + 1} (mis. Semen)`"
        :aria-label="`Nama barang ${i + 1}`"
      />
      <div class="col-span-2 grid grid-cols-[1fr_1fr_auto] gap-2 sm:contents">
        <input
          v-model="item.qty"
          :class="[inputClass, 'tabular']"
          inputmode="decimal"
          placeholder="Jumlah"
          :aria-label="`Jumlah barang ${i + 1}`"
        />
        <input
          v-model="item.unit"
          :class="inputClass"
          list="unit-options"
          placeholder="Satuan"
          :aria-label="`Satuan barang ${i + 1}`"
        />
        <button
          type="button"
          class="grid size-12 place-items-center rounded-xl text-muted hover:bg-danger-soft hover:text-danger disabled:opacity-30"
          :disabled="items.length === 1"
          aria-label="Hapus barang"
          @click="remove(item.key)"
        >
          <Trash2 class="size-4" />
        </button>
      </div>
    </div>
    <datalist id="unit-options">
      <option v-for="u in UNITS" :key="u" :value="u" />
    </datalist>
    <button
      type="button"
      class="flex h-11 items-center justify-center gap-2 rounded-xl border-2 border-dashed border-line text-sm font-semibold text-primary-800 hover:border-primary-200 hover:bg-primary-50"
      @click="add"
    >
      <Plus class="size-4" />Tambah barang
    </button>
  </div>
</template>
