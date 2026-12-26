<script setup lang="ts">
import { Plus, Receipt, Trash2 } from 'lucide-vue-next'
import { computed, ref } from 'vue'
import type { Expense } from '@/shared/api/types'
import { formatDate, monthParam } from '@/shared/lib/date'
import { formatRupiah } from '@/shared/lib/rupiah'
import { useSubmit } from '@/shared/lib/useSubmit'
import AppButton from '@/shared/ui/AppButton.vue'
import ConfirmDialog from '@/shared/ui/ConfirmDialog.vue'
import EmptyState from '@/shared/ui/EmptyState.vue'
import FormAlert from '@/shared/ui/FormAlert.vue'
import MonthPicker from '@/shared/ui/MonthPicker.vue'
import PageHeader from '@/shared/ui/PageHeader.vue'
import { useCategories, useExpenseMutations, useExpenses } from './api'
import ExpenseForm from './ExpenseForm.vue'

const month = ref<string | null>(monthParam(new Date()))
const categoryId = ref<number | null>(null)
const range = computed(() => {
  if (!month.value) return {}
  const [y, m] = month.value.split('-').map(Number)
  return {
    from: `${month.value}-01`,
    to: `${month.value}-${String(new Date(y, m, 0).getDate()).padStart(2, '0')}`,
  }
})
const { data, isPending } = useExpenses(() => ({ ...range.value, categoryId: categoryId.value }))
const { data: categories } = useCategories()

const formOpen = ref(false)
const editing = ref<Expense | null>(null)
const deleting = ref<Expense | null>(null)
const deleteOpen = computed({
  get: () => deleting.value !== null,
  set: (v) => {
    if (!v) deleting.value = null
  },
})
const { remove } = useExpenseMutations()
const { busy, error, run } = useSubmit()

function open(e: Expense | null) {
  editing.value = e
  formOpen.value = true
}
async function doDelete() {
  const e = deleting.value
  if (e) await run(() => remove.mutateAsync(e.id), 'Pengeluaran dihapus')
  deleting.value = null
}
</script>

<template>
  <PageHeader title="Pengeluaran" subtitle="Biaya usaha bulanan di luar DO">
    <template #actions>
      <AppButton @click="open(null)"><Plus class="size-4" />Catat</AppButton>
    </template>
  </PageHeader>
  <FormAlert :message="error" class="mb-3" />
  <div class="mb-3 flex flex-wrap items-center gap-3">
    <MonthPicker v-model="month" allow-all />
  </div>
  <div class="-mx-4 mb-4 flex gap-2 overflow-x-auto px-4 pb-1 sm:mx-0 sm:flex-wrap sm:px-0">
    <button
      v-for="c in [{ id: null, name: 'Semua' }, ...(categories ?? [])]"
      :key="String(c.id)"
      type="button"
      class="h-9 shrink-0 rounded-full px-4 text-sm font-semibold transition"
      :class="
        categoryId === c.id
          ? 'bg-primary-900 text-white'
          : 'bg-surface text-ink/70 shadow-[var(--shadow-card)]'
      "
      @click="categoryId = c.id"
    >
      {{ c.name }}
    </button>
  </div>

  <div v-if="isPending" class="card h-48 animate-pulse" />
  <template v-else>
    <div class="hero mb-4 flex items-center justify-between p-5">
      <div>
        <p class="text-xs font-semibold tracking-wider text-white/60 uppercase">Total</p>
        <p class="tabular text-2xl font-bold">{{ formatRupiah(data?.total ?? 0) }}</p>
      </div>
      <p class="text-sm text-white/70">{{ data?.items.length ?? 0 }} catatan</p>
    </div>
    <div v-if="!data?.items.length" class="card">
      <EmptyState
        :icon="Receipt"
        title="Belum ada pengeluaran"
        text="Gaji, sewa, listrik, dan biaya lain di luar DO."
      />
    </div>
    <ul v-else class="card divide-y divide-line/70 overflow-hidden">
      <li v-for="e in data.items" :key="e.id" class="flex items-center gap-3 px-4 py-3">
        <button type="button" class="min-w-0 flex-1 text-left" @click="open(e)">
          <p class="truncate font-semibold">{{ e.description || e.category.name }}</p>
          <p class="text-xs text-muted">
            {{ formatDate(e.date) }} · {{ e.category.name
            }}<span v-if="e.vehicle"> · {{ e.vehicle.plate }}</span>
          </p>
        </button>
        <span class="tabular font-semibold">{{ formatRupiah(e.amount) }}</span>
        <button
          type="button"
          class="grid size-8 place-items-center rounded-full text-muted hover:bg-danger-soft hover:text-danger"
          aria-label="Hapus"
          @click="deleting = e"
        >
          <Trash2 class="size-4" />
        </button>
      </li>
    </ul>
  </template>
  <ExpenseForm v-model="formOpen" :item="editing" />
  <ConfirmDialog
    v-model="deleteOpen"
    title="Hapus pengeluaran?"
    message="Catatan ini akan dihapus. Riwayat perubahan tetap menyimpan isinya."
    :loading="busy"
    @confirm="doDelete"
  />
</template>
