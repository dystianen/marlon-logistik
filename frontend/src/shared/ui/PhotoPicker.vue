<script setup lang="ts">
import { Camera, Images, LoaderCircle, X } from 'lucide-vue-next'
import { computed, ref } from 'vue'
import { api, ApiError, apiUpload } from '@/shared/api/client'
import { compressImage } from '@/shared/lib/compressImage'
import ConfirmDialog from '@/shared/ui/ConfirmDialog.vue'
import FormAlert from '@/shared/ui/FormAlert.vue'

/** Photos attached to a record: take/pick, compress, upload, remove. */
const props = withDefaults(
  defineProps<{
    photos: { id: number; url: string }[]
    /** API path that takes a raw image body, e.g. `/orders/1/receipt/photos`. */
    uploadPath: string
    /** API path of one photo, for deleting it. */
    deletePath: (id: number) => string
    /** What the photos are, e.g. "surat jalan" or "nota". */
    noun?: string
  }>(),
  { noun: 'surat jalan' },
)
const emit = defineEmits<{ changed: [] }>()

const sources = [
  { key: 'camera', label: 'Kamera', icon: Camera, capture: 'environment' as const },
  { key: 'gallery', label: 'Galeri', icon: Images, capture: undefined },
]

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
      await apiUpload(props.uploadPath, blob, 'image/jpeg')
      emit('changed')
    } catch (err) {
      error.value = err instanceof Error ? err.message : 'Gagal mengunggah foto'
    } finally {
      busy.value--
    }
  }
  input.value = ''
}

/** Photo waiting for confirmation: a deleted photo cannot be restored. */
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
    await api('DELETE', props.deletePath(id))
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
          <img :src="p.url" :alt="`Foto ${noun}`" class="size-full object-cover" loading="lazy" />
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
      <div
        v-if="busy"
        class="flex aspect-[3/4] flex-col items-center justify-center gap-1.5 rounded-xl border-2 border-dashed border-primary-200 bg-primary-50 text-xs font-semibold text-accent"
      >
        <LoaderCircle class="size-6 animate-spin" />
        Mengunggah…
      </div>
      <template v-else>
        <!-- Camera opens straight to the back camera; gallery picks existing photos. -->
        <label
          v-for="src in sources"
          :key="src.key"
          class="flex aspect-[3/4] cursor-pointer flex-col items-center justify-center gap-1.5 rounded-xl border-2 border-dashed border-primary-200 bg-primary-50 px-1 text-center text-xs font-semibold text-accent"
        >
          <component :is="src.icon" class="size-6" />
          {{ src.label }}
          <input
            type="file"
            accept="image/*"
            :capture="src.capture"
            multiple
            class="sr-only"
            @change="onPick"
          />
        </label>
      </template>
    </div>
    <ConfirmDialog
      v-model="confirmOpen"
      title="Hapus foto?"
      :message="`Foto ${noun} ini akan dihapus permanen dan tidak bisa dikembalikan.`"
      confirm-label="Hapus foto"
      @confirm="remove"
    />
    <Teleport to="body">
      <div
        v-if="preview"
        class="fixed inset-0 z-[70] grid place-items-center bg-black/85 p-4"
        @click="preview = null"
      >
        <img :src="preview" :alt="`Foto ${noun}`" class="max-h-full max-w-full rounded-lg" />
      </div>
    </Teleport>
  </div>
</template>
