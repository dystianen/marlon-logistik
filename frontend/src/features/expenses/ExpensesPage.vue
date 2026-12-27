<script setup lang="ts">
import { Plus, Receipt, Trash2 } from 'lucide-vue-next'
import { computed, ref } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { useVehicles } from '@/features/vehicles/api'
import { api, withQuery } from '@/shared/api/client'
import type { Expense } from '@/shared/api/types'
import { formatDate, monthParam, periodLabel } from '@/shared/lib/date'
import {
  activeExpenseFilters,
  expenseApiParams,
  expenseQuery,
  type ExpenseFilterState,
  parseExpenseQuery,
} from '@/shared/lib/filters'
import { formatRupiah } from '@/shared/lib/rupiah'
import { useInfiniteList } from '@/shared/lib/useInfiniteList'
import { useSubmit } from '@/shared/lib/useSubmit'
import AppButton from '@/shared/ui/AppButton.vue'
import AppSelect from '@/shared/ui/AppSelect.vue'
import ChoiceChips from '@/shared/ui/ChoiceChips.vue'
import ConfirmDialog from '@/shared/ui/ConfirmDialog.vue'
import EmptyState from '@/shared/ui/EmptyState.vue'
import FilterBar from '@/shared/ui/FilterBar.vue'
import FilterSheet from '@/shared/ui/FilterSheet.vue'
import FormAlert from '@/shared/ui/FormAlert.vue'
import InfiniteSentinel from '@/shared/ui/InfiniteSentinel.vue'
import ListError from '@/shared/ui/ListError.vue'
import PageHeader from '@/shared/ui/PageHeader.vue'
import PeriodField from '@/shared/ui/PeriodField.vue'
import { useCategories, useExpenseMutations } from './api'
import ExpenseForm from './ExpenseForm.vue'
import { useAuth } from '@/features/auth/store'

const auth = useAuth()
interface ExpensePage {
  items: Expense[]
  total: number
  count: number
  nextCursor: string | null
}

const route = useRoute()
const router = useRouter()
const thisMonth = monthParam(new Date())
const state = computed(() => parseExpenseQuery(route.query, thisMonth))
function setState(s: ExpenseFilterState) {
  void router.replace({ query: expenseQuery(s, thisMonth) })
}

const { data: categories } = useCategories()
const { data: vehicles } = useVehicles()
const list = useInfiniteList<Expense, ExpensePage>(
  () => ['expenses', 'page', expenseApiParams(state.value)],
  (cursor) =>
    api<ExpensePage>(
      'GET',
      withQuery('/expenses', { ...expenseApiParams(state.value), limit: 30, cursor }),
    ),
)
const first = computed(() => list.firstPage.value)

const sheetOpen = ref(false)
const defaults: ExpenseFilterState = {
  month: thisMonth,
  from: null,
  to: null,
  categoryId: null,
  vehicleId: null,
}
const categoryOptions = computed(() =>
  (categories.value ?? []).map((c) => ({ value: c.id, label: c.name })),
)
const vehicleOptions = computed(() => [
  { value: null as number | null, label: 'Semua truk' },
  ...(vehicles.value ?? []).map((v) => ({ value: v.id as number | null, label: v.plate })),
])
const chips = computed(() =>
  activeExpenseFilters(state.value).map(({ key }) => ({
    key,
    label:
      key === 'categoryId'
        ? (categories.value?.find((c) => c.id === state.value.categoryId)?.name ?? 'Kategori')
        : (vehicles.value?.find((v) => v.id === state.value.vehicleId)?.plate ?? 'Truk'),
  })),
)
function removeChip(key: string) {
  setState({ ...state.value, [key]: null })
}
const periodText = computed(() =>
  state.value.month || (state.value.from && state.value.to)
    ? periodLabel(state.value)
    : 'Semua waktu',
)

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
function loadMore() {
  if (list.hasNextPage.value && !list.isFetchingNextPage.value) void list.fetchNextPage()
}
</script>

<template>
  <PageHeader title="Pengeluaran" subtitle="Biaya usaha bulanan di luar DO">
    <template #actions>
      <AppButton @click="open(null)"><Plus class="size-4" />Catat</AppButton>
    </template>
  </PageHeader>
  <FormAlert :message="error" class="mb-3" />

  <FilterBar
    :count="chips.length"
    :period="periodText"
    :chips="chips"
    @open="sheetOpen = true"
    @remove="removeChip"
  />
  <FilterSheet
    v-model:open="sheetOpen"
    title="Filter pengeluaran"
    :value="state"
    :defaults="defaults"
    @apply="setState"
  >
    <template #default="{ draft }">
      <PeriodField :model-value="draft" @update:model-value="(p) => Object.assign(draft, p)" />
      <ChoiceChips v-model="draft.categoryId" label="Kategori" :options="categoryOptions" />
      <AppSelect v-model="draft.vehicleId" label="Truk" :options="vehicleOptions" />
    </template>
  </FilterSheet>

  <div v-if="list.isPending.value" class="flex flex-col gap-3">
    <div class="skeleton h-20 rounded-[var(--radius-card)]" />
    <div class="skeleton h-64 rounded-[var(--radius-card)]" />
  </div>
  <ListError v-else-if="list.isError.value" :error="list.error.value" @retry="list.refetch()" />
  <template v-else>
    <div class="hero reveal mb-4 flex items-center justify-between p-5">
      <div>
        <p class="text-xs font-semibold tracking-wider text-white/60 uppercase">Total</p>
        <p class="tabular text-2xl font-bold">{{ formatRupiah(first?.total ?? 0) }}</p>
      </div>
      <p class="text-sm text-white/70">{{ first?.count ?? 0 }} catatan</p>
    </div>
    <div v-if="!list.items.value.length" class="card reveal">
      <EmptyState
        :icon="Receipt"
        title="Tidak ada pengeluaran"
        text="Gaji, sewa, listrik, dan biaya lain di luar DO."
      />
    </div>
    <ul v-else class="card reveal divide-y divide-line/70 overflow-hidden">
      <li v-for="e in list.items.value" :key="e.id" class="flex items-center gap-3 px-4 py-3">
        <button
          type="button"
          class="press min-w-0 flex-1 text-left disabled:cursor-default"
          :disabled="!auth.canEdit(e)"
          @click="open(e)"
        >
          <p class="truncate font-semibold">{{ e.description || e.category.name }}</p>
          <p class="text-xs text-muted">
            {{ formatDate(e.date) }} · {{ e.category.name
            }}<span v-if="e.vehicle"> · {{ e.vehicle.plate }}</span>
          </p>
        </button>
        <span class="tabular font-semibold">{{ formatRupiah(e.amount) }}</span>
        <button
          v-if="auth.canEdit(e)"
          type="button"
          class="grid size-8 place-items-center rounded-full text-muted hover:bg-danger-soft hover:text-danger"
          aria-label="Hapus"
          @click="deleting = e"
        >
          <Trash2 class="size-4" />
        </button>
      </li>
    </ul>
    <InfiniteSentinel
      v-if="list.items.value.length"
      :loading="list.isFetchingNextPage.value"
      :done="!list.hasNextPage.value"
      @visible="loadMore"
    />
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
