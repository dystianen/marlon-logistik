<script setup lang="ts">
import { KeyRound, Trash2, UserPlus } from 'lucide-vue-next'
import { computed, ref } from 'vue'
import { useAuth } from '@/features/auth/store'
import type { User, UserRole } from '@/shared/api/types'
import { useSubmit } from '@/shared/lib/useSubmit'
import AppButton from '@/shared/ui/AppButton.vue'
import AppInput from '@/shared/ui/AppInput.vue'
import ChoiceChips from '@/shared/ui/ChoiceChips.vue'
import ConfirmDialog from '@/shared/ui/ConfirmDialog.vue'
import FormAlert from '@/shared/ui/FormAlert.vue'
import Modal from '@/shared/ui/Modal.vue'
import PasswordInput from '@/shared/ui/PasswordInput.vue'
import { useSettingsMutations, useUsers } from './api'

const MIN = 8
const auth = useAuth()
const { data } = useUsers()
const { addUser, removeUser, setPassword, setRole } = useSettingsMutations()

const ROLES: { value: UserRole; label: string }[] = [
  { value: 'admin', label: 'Admin' },
  { value: 'staf', label: 'Staf' },
]
const roleLabel = (r: UserRole) => (r === 'admin' ? 'Admin' : 'Staf')

const addOpen = ref(false)
const emptyForm = () => ({ email: '', name: '', password: '' })
const form = ref(emptyForm())
const role = ref<UserRole | null>('staf')
const add = useSubmit()
async function submitAdd() {
  const ok = await add.run(
    () => addUser.mutateAsync({ ...form.value, role: role.value ?? 'staf' }),
    'Pengguna ditambahkan',
  )
  if (ok) {
    addOpen.value = false
    form.value = emptyForm()
    role.value = 'staf'
  }
}

const pwUser = ref<User | null>(null)
const pwOpen = computed({
  get: () => pwUser.value !== null,
  set: (v) => {
    if (!v) pwUser.value = null
  },
})
const newPassword = ref('')
const pw = useSubmit()
function openPassword(u: User) {
  newPassword.value = ''
  pw.error.value = null
  pwUser.value = u
}
async function submitPassword() {
  const u = pwUser.value
  if (!u) return
  const ok = await pw.run(async () => {
    await setPassword.mutateAsync({ id: u.id, password: newPassword.value })
    return true
  }, 'Password diganti')
  if (ok) pwUser.value = null
}

const roleSubmit = useSubmit()
function toggleRole(u: User) {
  const next: UserRole = u.role === 'admin' ? 'staf' : 'admin'
  return roleSubmit.run(
    () => setRole.mutateAsync({ id: u.id, role: next }),
    `${u.name ?? u.email} sekarang ${roleLabel(next)}`,
  )
}

const deleting = ref<User | null>(null)
const deleteOpen = computed({
  get: () => deleting.value !== null,
  set: (v) => {
    if (!v) deleting.value = null
  },
})
const del = useSubmit()
async function remove() {
  const u = deleting.value
  deleting.value = null
  if (u) await del.run(() => removeUser.mutateAsync(u.id), 'Pengguna dihapus')
}
</script>

<template>
  <section class="card p-4 lg:p-5">
    <div class="mb-4 flex items-start justify-between gap-3">
      <div>
        <h2 class="font-bold">Pengguna</h2>
        <p class="text-sm text-muted">
          <b>Admin</b> bisa semua. <b>Staf</b> bisa input dan melihat semua data, tapi hanya bisa
          mengubah atau menghapus data yang ia input sendiri dalam 24 jam.
        </p>
      </div>
      <AppButton v-if="auth.isAdmin" size="sm" class="shrink-0" @click="addOpen = true"
        ><UserPlus class="size-4" />Tambah</AppButton
      >
    </div>
    <FormAlert :message="del.error.value ?? roleSubmit.error.value" class="mb-3" />
    <ul class="divide-y divide-line/70 rounded-xl border border-line">
      <li v-for="u in data" :key="u.id" class="flex items-center gap-3 px-3 py-2.5">
        <span
          class="grid size-9 shrink-0 place-items-center rounded-full bg-primary-100 text-sm font-bold text-accent"
        >
          {{ (u.name ?? u.email).slice(0, 1).toUpperCase() }}
        </span>
        <div class="min-w-0 flex-1">
          <p class="truncate text-sm font-semibold">
            {{ u.name ?? u.email }}
            <span v-if="u.id === auth.user?.id" class="font-normal text-muted">(Anda)</span>
          </p>
          <p v-if="u.name" class="truncate text-xs text-muted">{{ u.email }}</p>
        </div>
        <button
          v-if="auth.isAdmin && u.id !== auth.user?.id"
          type="button"
          class="press h-7 shrink-0 rounded-full px-2.5 text-xs font-semibold"
          :class="u.role === 'admin' ? 'bg-primary-900 text-white' : 'bg-primary-100 text-accent'"
          :title="`Ubah jadi ${roleLabel(u.role === 'admin' ? 'staf' : 'admin')}`"
          :disabled="roleSubmit.busy.value"
          @click="toggleRole(u)"
        >
          {{ roleLabel(u.role) }}
        </button>
        <span
          v-else
          class="h-7 shrink-0 rounded-full px-2.5 text-xs leading-7 font-semibold"
          :class="u.role === 'admin' ? 'bg-primary-900 text-white' : 'bg-primary-100 text-accent'"
        >
          {{ roleLabel(u.role) }}
        </span>
        <button
          v-if="auth.isAdmin || u.id === auth.user?.id"
          type="button"
          class="grid size-9 place-items-center rounded-full text-muted hover:bg-primary-50 hover:text-accent"
          :aria-label="`Ganti password ${u.email}`"
          title="Ganti password"
          @click="openPassword(u)"
        >
          <KeyRound class="size-4" />
        </button>
        <button
          v-if="auth.isAdmin && u.id !== auth.user?.id"
          type="button"
          class="grid size-9 place-items-center rounded-full text-muted hover:bg-danger-soft hover:text-danger"
          :aria-label="`Hapus ${u.email}`"
          title="Hapus pengguna"
          @click="deleting = u"
        >
          <Trash2 class="size-4" />
        </button>
      </li>
    </ul>

    <Modal v-model="addOpen" title="Tambah pengguna">
      <form class="flex flex-col gap-4" @submit.prevent="submitAdd">
        <FormAlert :message="add.error.value" />
        <AppInput
          v-model="form.email"
          label="Email"
          type="email"
          inputmode="email"
          autocomplete="off"
          required
        />
        <AppInput v-model="form.name" label="Nama" hint="Boleh dikosongkan" autocomplete="off" />
        <ChoiceChips v-model="role" label="Tipe" :options="ROLES" />
        <PasswordInput
          v-model="form.password"
          label="Password"
          :hint="`Minimal ${MIN} karakter. Berikan ke pengguna ini secara langsung.`"
          autocomplete="new-password"
          :minlength="MIN"
          required
        />
        <AppButton type="submit" block :loading="add.busy.value">Tambah pengguna</AppButton>
      </form>
    </Modal>

    <Modal v-model="pwOpen" :title="`Ganti password`">
      <form class="flex flex-col gap-4" @submit.prevent="submitPassword">
        <p class="text-sm text-muted">
          Untuk <span class="font-semibold text-ink">{{ pwUser?.email }}</span>. Pengguna ini akan
          keluar dari perangkat lain dan harus masuk lagi dengan password baru.
        </p>
        <FormAlert :message="pw.error.value" />
        <PasswordInput
          v-model="newPassword"
          label="Password baru"
          :hint="`Minimal ${MIN} karakter`"
          autocomplete="new-password"
          :minlength="MIN"
          required
        />
        <AppButton type="submit" block :loading="pw.busy.value">Simpan password</AppButton>
      </form>
    </Modal>

    <ConfirmDialog
      v-model="deleteOpen"
      title="Hapus pengguna?"
      :message="`${deleting?.email ?? ''} tidak bisa masuk lagi setelah dihapus.`"
      @confirm="remove"
    />
  </section>
</template>
