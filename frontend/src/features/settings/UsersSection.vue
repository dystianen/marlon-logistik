<script setup lang="ts">
import { Trash2, UserPlus } from 'lucide-vue-next'
import { computed, ref } from 'vue'
import { useAuth } from '@/features/auth/store'
import type { User } from '@/shared/api/types'
import { useSubmit } from '@/shared/lib/useSubmit'
import AppButton from '@/shared/ui/AppButton.vue'
import ConfirmDialog from '@/shared/ui/ConfirmDialog.vue'
import FormAlert from '@/shared/ui/FormAlert.vue'
import { inputClass } from '@/shared/ui/inputClass'
import { useSettingsMutations, useUsers } from './api'

const auth = useAuth()
const { data } = useUsers()
const email = ref('')
const deleting = ref<User | null>(null)
const deleteOpen = computed({
  get: () => deleting.value !== null,
  set: (v) => {
    if (!v) deleting.value = null
  },
})
const { addUser, removeUser } = useSettingsMutations()
const { busy, error, run } = useSubmit()

async function add() {
  const ok = await run(() => addUser.mutateAsync(email.value), 'Pengguna ditambahkan')
  if (ok) email.value = ''
}
async function remove() {
  const u = deleting.value
  deleting.value = null
  if (u) await run(() => removeUser.mutateAsync(u.id), 'Pengguna dihapus')
}
</script>

<template>
  <section class="card p-4 lg:p-5">
    <h2 class="font-bold">Pengguna</h2>
    <p class="mb-4 text-sm text-muted">
      Email Google yang boleh masuk. Semua pengguna punya akses yang sama.
    </p>
    <FormAlert :message="error" class="mb-3" />
    <ul class="mb-4 divide-y divide-line/70 rounded-xl border border-line">
      <li v-for="u in data" :key="u.id" class="flex items-center gap-3 px-3 py-2.5">
        <span
          class="grid size-9 place-items-center rounded-full bg-primary-100 text-sm font-bold text-primary-900"
        >
          {{ (u.name ?? u.email).slice(0, 1).toUpperCase() }}
        </span>
        <div class="min-w-0 flex-1">
          <p class="truncate text-sm font-semibold">{{ u.name ?? u.email }}</p>
          <p v-if="u.name" class="truncate text-xs text-muted">{{ u.email }}</p>
        </div>
        <span v-if="u.id === auth.user?.id" class="text-xs font-semibold text-muted">Anda</span>
        <button
          v-else
          type="button"
          class="grid size-8 place-items-center rounded-full text-muted hover:bg-danger-soft hover:text-danger"
          aria-label="Hapus pengguna"
          @click="deleting = u"
        >
          <Trash2 class="size-4" />
        </button>
      </li>
    </ul>
    <form class="flex gap-2" @submit.prevent="add">
      <input
        v-model="email"
        type="email"
        required
        :class="inputClass"
        placeholder="email@gmail.com"
      />
      <AppButton type="submit" :loading="busy" class="shrink-0"
        ><UserPlus class="size-4" />Tambah</AppButton
      >
    </form>
    <ConfirmDialog
      v-model="deleteOpen"
      title="Hapus pengguna?"
      :message="`${deleting?.email ?? ''} tidak bisa masuk lagi setelah dihapus.`"
      @confirm="remove"
    />
  </section>
</template>
