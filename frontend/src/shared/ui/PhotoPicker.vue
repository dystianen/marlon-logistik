<script setup lang="ts">
import { Camera, LoaderCircle, X } from 'lucide-vue-next'
import { computed, ref } from 'vue'
import { api, ApiError, apiUpload } from '@/shared/api/client'
import { compressImage } from '@/shared/lib/compressImage'
import ConfirmDialog from '@/shared/ui/ConfirmDialog.vue'
import FormAlert from '@/shared/ui/FormAlert.vue'

/** Delivery-note photos of an order's receipt: take/pick, compress, upload, remove. */
const props = defineProps<{ orderId: number; photos: { id: number; url: string }[] }>()
const emit = defineEmits<{ changed: [] }>()

const busy = ref(0)
const error = ref<string | null>(null)
const preview = ref<string | null>(null)

async function onPick(e: Event) {
  const input = e.target as HTMLInputElement
  const files = Array.from(input.files ?? [])
  error.value = null
  for (const file of files) {
    busy.value++
    try {
      const blob = await compressImage(file)
      await apiUpload(`/orders/${props.orderId}/receipt/photos`, blob, 'image/jpeg')
      emit('changed')
    } catch (err) {
      error.value = err instanceof Error ? err.message : 'Gagal mengunggah foto'
    } finally {
      busy.value--
    }
  }
  input.value = ''
}

/** Photo waiting for confirmation: the signed delivery note cannot be restored. */
const confirmId = ref<number | null>(null)
const confirmOpen = computed({
  get: () => confirmId.value !== null,
  set: (v) => {
    if (!v) confirmId.value = null
  },
})

async function remove() {
  const id = confirmId.value
  confirmId.value = null
  if (id === null) return
  try {
    await api('DELETE', `/photos/${id}`)
    emit('changed')
  } catch (err) {
    error.value = err instanceof ApiError ? err.message : 'Gagal menghapus foto'
  }
}
</script>

<template>
  <div class="flex flex-col gap-3">
    <FormAlert :message="error" />
    <div class="grid grid-cols-3 gap-2 sm:grid-cols-4">
      <div
        v-for="p in photos"
        :key="p.id"
        class="relative aspect-[3/4] overflow-hidden rounded-xl bg-bg"
      >
        <button type="button" class="size-full" @click="preview = p.url">
          <img :src="p.url" alt="Foto surat jalan" class="size-full object-cover" loading="lazy" />
        </button>
        <button
          type="button"
          class="absolute top-1.5 right-1.5 grid size-7 place-items-center rounded-full bg-ink/70 text-white"
          aria-label="Hapus foto"
          @click="confirmId = p.id"
        >
          <X class="size-4" />
        </button>
      </div>
      <label
        class="flex aspect-[3/4] cursor-pointer flex-col items-center justify-center gap-1.5 rounded-xl border-2 border-dashed border-primary-200 bg-primary-50 text-xs font-semibold text-primary-800"
      >
        <LoaderCircle v-if="busy" class="size-6 animate-spin" />
        <Camera v-else class="size-6" />
        {{ busy ? 'Mengunggah…' : 'Foto surat jalan' }}
        <input
          type="file"
          accept="image/*"
          capture="environment"
          multiple
          class="sr-only"
          @change="onPick"
        />
      </label>
    </div>
    <ConfirmDialog
      v-model="confirmOpen"
      title="Hapus foto?"
      message="Foto surat jalan ini akan dihapus permanen dan tidak bisa dikembalikan."
      confirm-label="Hapus foto"
      @confirm="remove"
    />
    <Teleport to="body">
      <div
        v-if="preview"
        class="fixed inset-0 z-[70] grid place-items-center bg-black/85 p-4"
        @click="preview = null"
      >
        <img :src="preview" alt="Foto surat jalan" class="max-h-full max-w-full rounded-lg" />
      </div>
    </Teleport>
  </div>
</template>
