<script setup lang="ts">
import { Check, Pencil, Plus, Trash2, X } from 'lucide-vue-next'
import { ref } from 'vue'
import { useCategories, useExpenseMutations } from '@/features/expenses/api'
import { useSubmit } from '@/shared/lib/useSubmit'
import AppButton from '@/shared/ui/AppButton.vue'
import FormAlert from '@/shared/ui/FormAlert.vue'
import { inputClass } from '@/shared/ui/inputClass'
import { useAuth } from '@/features/auth/store'

const auth = useAuth()
const { data } = useCategories()
const { saveCategory, removeCategory } = useExpenseMutations()
const { busy, error, run } = useSubmit()
const newName = ref('')
const editingId = ref<number | null>(null)
const editName = ref('')

async function add() {
  const ok = await run(
    () => saveCategory.mutateAsync({ name: newName.value }),
    'Kategori ditambahkan',
  )
  if (ok) newName.value = ''
}
async function rename(id: number) {
  const ok = await run(
    () => saveCategory.mutateAsync({ id, name: editName.value }),
    'Kategori diubah',
  )
  if (ok) editingId.value = null
}
function remove(id: number) {
  return run(() => removeCategory.mutateAsync(id), 'Kategori dihapus')
}
</script>

<template>
  <section class="card p-4 lg:p-5">
    <h2 class="font-bold">Kategori pengeluaran</h2>
    <p class="mb-4 text-sm text-muted">Kategori yang sudah dipakai tidak bisa dihapus.</p>
    <FormAlert :message="error" class="mb-3" />
    <ul class="mb-4 divide-y divide-line/70 rounded-xl border border-line">
      <li v-for="c in data" :key="c.id" class="flex items-center gap-2 px-3 py-2">
        <template v-if="editingId === c.id">
          <input
            v-model="editName"
            :class="[inputClass, 'h-10']"
            @keydown.enter.prevent="rename(c.id)"
          />
          <button
            type="button"
            class="grid size-9 place-items-center rounded-full text-accent hover:bg-primary-50"
            aria-label="Simpan"
            @click="rename(c.id)"
          >
            <Check class="size-4" />
          </button>
          <button
            type="button"
            class="grid size-9 place-items-center rounded-full text-muted hover:bg-bg"
            aria-label="Batal"
            @click="editingId = null"
          >
            <X class="size-4" />
          </button>
        </template>
        <template v-else>
          <span class="flex-1 text-sm font-medium">{{ c.name }}</span>
          <template v-if="auth.isAdmin">
            <button
              type="button"
              class="grid size-9 place-items-center rounded-full text-muted hover:bg-bg"
              aria-label="Ubah"
              @click="((editingId = c.id), (editName = c.name))"
            >
              <Pencil class="size-4" />
            </button>
            <button
              type="button"
              class="grid size-9 place-items-center rounded-full text-muted hover:bg-danger-soft hover:text-danger"
              aria-label="Hapus"
              @click="remove(c.id)"
            >
              <Trash2 class="size-4" />
            </button>
          </template>
        </template>
      </li>
    </ul>
    <form class="flex gap-2" @submit.prevent="add">
      <input v-model="newName" required :class="inputClass" placeholder="Nama kategori baru" />
      <AppButton type="submit" :loading="busy" class="shrink-0"
        ><Plus class="size-4" />Tambah</AppButton
      >
    </form>
  </section>
</template>
