<script setup lang="ts">
import { Pencil, Plus, Trash2, Users, Wallet } from 'lucide-vue-next'
import { computed, reactive, ref } from 'vue'
import type { Customer } from '@/shared/api/types'
import { formatRupiah, formatRupiahShort } from '@/shared/lib/rupiah'
import { useSubmit } from '@/shared/lib/useSubmit'
import AppButton from '@/shared/ui/AppButton.vue'
import AppInput from '@/shared/ui/AppInput.vue'
import ConfirmDialog from '@/shared/ui/ConfirmDialog.vue'
import EmptyState from '@/shared/ui/EmptyState.vue'
import FormAlert from '@/shared/ui/FormAlert.vue'
import Modal from '@/shared/ui/Modal.vue'
import PageHeader from '@/shared/ui/PageHeader.vue'
import { useCustomerMutations, useCustomers } from './api'
import DepositDialog from './DepositDialog.vue'
import { useAuth } from '@/features/auth/store'

const auth = useAuth()
const { data, isPending } = useCustomers()
const m = useCustomerMutations()
const form = reactive({ name: '', phone: '', address: '' })
const editing = ref<Customer | null>(null)
const formOpen = ref(false)
const deleting = ref<Customer | null>(null)
const deleteOpen = computed({
  get: () => deleting.value !== null,
  set: (v) => {
    if (!v) deleting.value = null
  },
})
const depositFor = ref<Customer | null>(null)
const depositOpen = ref(false)
function openDeposit(c: Customer) {
  depositFor.value = c
  depositOpen.value = true
}
const { busy, error, run } = useSubmit()
const pageError = useSubmit()

function open(c: Customer | null) {
  editing.value = c
  Object.assign(form, { name: c?.name ?? '', phone: c?.phone ?? '', address: c?.address ?? '' })
  error.value = null
  formOpen.value = true
}

async function submit() {
  const ok = await run(
    () =>
      m.save.mutateAsync({
        id: editing.value?.id,
        input: { name: form.name, phone: form.phone || null, address: form.address || null },
      }),
    'Customer disimpan',
  )
  if (ok) formOpen.value = false
}

async function remove() {
  const c = deleting.value
  deleting.value = null
  if (c) await pageError.run(() => m.remove.mutateAsync(c.id), 'Customer dihapus')
}
</script>

<template>
  <PageHeader title="Customer">
    <template #actions>
      <AppButton @click="open(null)"><Plus class="size-4" />Customer</AppButton>
    </template>
  </PageHeader>
  <FormAlert :message="pageError.error.value" class="mb-3" />
  <div v-if="isPending" class="card h-40 animate-pulse" />
  <div v-else-if="!data?.length" class="card">
    <EmptyState
      :icon="Users"
      title="Belum ada customer"
      text="Customer juga otomatis tersimpan saat membuat DO."
    />
  </div>
  <ul v-else class="card divide-y divide-line/70 overflow-hidden">
    <li v-for="c in data" :key="c.id" class="flex items-center gap-3 px-4 py-3">
      <span
        class="grid size-10 shrink-0 place-items-center rounded-full bg-primary-100 font-bold text-accent"
      >
        {{ c.name.slice(0, 1).toUpperCase() }}
      </span>
      <div class="min-w-0 flex-1">
        <p class="truncate font-semibold">{{ c.name }}</p>
        <p class="truncate text-xs text-muted">
          {{ [c.phone, c.address].filter(Boolean).join(' · ') || '–' }}
        </p>
      </div>
      <button
        v-if="c.depositBalance > 0"
        type="button"
        class="press flex h-8 shrink-0 items-center gap-1 rounded-full bg-primary-100 px-2.5 text-xs font-semibold text-accent"
        :aria-label="`Deposit ${c.name}: ${formatRupiah(c.depositBalance)}`"
        @click="openDeposit(c)"
      >
        <Wallet class="size-3.5" />
        <span class="tabular">{{ formatRupiahShort(c.depositBalance) }}</span>
      </button>
      <button
        v-else
        type="button"
        class="grid size-9 shrink-0 place-items-center rounded-full text-muted hover:bg-bg"
        :aria-label="`Deposit ${c.name}`"
        title="Deposit"
        @click="openDeposit(c)"
      >
        <Wallet class="size-4" />
      </button>
      <button
        v-if="auth.canEdit(c)"
        type="button"
        class="grid size-9 place-items-center rounded-full text-muted hover:bg-bg"
        aria-label="Ubah"
        @click="open(c)"
      >
        <Pencil class="size-4" />
      </button>
      <button
        v-if="auth.canEdit(c)"
        type="button"
        class="grid size-9 place-items-center rounded-full text-muted hover:bg-danger-soft hover:text-danger"
        aria-label="Hapus"
        @click="deleting = c"
      >
        <Trash2 class="size-4" />
      </button>
    </li>
  </ul>

  <Modal v-model="formOpen" :title="editing ? 'Ubah customer' : 'Tambah customer'">
    <form id="customer-form" class="flex flex-col gap-4" @submit.prevent="submit">
      <FormAlert :message="error" />
      <AppInput v-model="form.name" label="Nama" required />
      <AppInput v-model="form.phone" label="Telepon" inputmode="tel" />
      <AppInput v-model="form.address" label="Alamat" multiline />
    </form>
    <template #footer>
      <AppButton type="submit" form="customer-form" size="lg" block :loading="busy"
        >Simpan</AppButton
      >
    </template>
  </Modal>
  <DepositDialog v-model="depositOpen" :customer="depositFor" />
  <ConfirmDialog
    v-model="deleteOpen"
    title="Hapus customer?"
    :message="`${deleting?.name ?? ''} hanya bisa dihapus kalau belum punya DO.`"
    @confirm="remove"
  />
</template>
