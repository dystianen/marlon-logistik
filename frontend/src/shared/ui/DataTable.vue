<script setup lang="ts" generic="Row">
/**
 * A table on desktop (≥ 768px); below that each row renders through the `card` slot.
 * Cells render through `#cell-<key>` slots when given, else `format(row)` or the raw value.
 */
export interface Column<R> {
  key: string
  label: string
  align?: 'left' | 'right'
  format?: (row: R) => string
}

defineProps<{ columns: Column<Row>[]; rows: Row[]; rowKey: (row: Row) => string | number }>()
const emit = defineEmits<{ select: [row: Row] }>()

function raw(row: Row, key: string): unknown {
  return (row as Record<string, unknown>)[key]
}
</script>

<template>
  <div class="hidden overflow-hidden md:block">
    <table class="w-full text-sm">
      <thead>
        <tr class="border-b border-line text-left text-xs text-muted">
          <th
            v-for="c in columns"
            :key="c.key"
            class="px-4 py-3 font-semibold"
            :class="c.align === 'right' && 'text-right'"
          >
            {{ c.label }}
          </th>
        </tr>
      </thead>
      <tbody>
        <tr
          v-for="row in rows"
          :key="rowKey(row)"
          class="cursor-pointer border-b border-line/70 last:border-0 hover:bg-primary-50/60"
          @click="emit('select', row)"
        >
          <td
            v-for="c in columns"
            :key="c.key"
            class="px-4 py-3"
            :class="c.align === 'right' && 'tabular text-right'"
          >
            <slot :name="`cell-${c.key}`" :row="row">
              {{ c.format ? c.format(row) : raw(row, c.key) }}
            </slot>
          </td>
        </tr>
      </tbody>
    </table>
  </div>
  <ul class="divide-y divide-line/70 md:hidden">
    <li v-for="row in rows" :key="rowKey(row)">
      <slot name="card" :row="row" />
    </li>
  </ul>
</template>
