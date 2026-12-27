<script setup lang="ts">
import { Download, Share, X } from 'lucide-vue-next'
import { computed } from 'vue'
import AppButton from '@/shared/ui/AppButton.vue'
import { useInstall } from './useInstall'

const { canPrompt, ios, dismissed, install, dismissBanner } = useInstall()
const show = computed(() => !dismissed.value && (canPrompt.value || ios))
</script>

<template>
  <div v-if="show" class="card mb-4 flex items-center gap-3 p-3.5 lg:hidden">
    <span
      class="grid size-10 shrink-0 place-items-center rounded-xl bg-primary-50 text-primary-800"
    >
      <Download class="size-5" />
    </span>
    <div class="min-w-0 flex-1 text-sm">
      <p class="font-semibold">Pasang Armada di HP</p>
      <p v-if="canPrompt" class="text-muted">Buka langsung dari layar utama.</p>
      <p v-else class="text-muted">
        Ketuk <Share class="inline size-3.5 align-[-2px]" /> <strong>Bagikan</strong> →
        <strong>Tambah ke Layar Utama</strong>.
      </p>
    </div>
    <AppButton v-if="canPrompt" size="sm" @click="install()">Install</AppButton>
    <button
      type="button"
      class="grid size-8 shrink-0 place-items-center rounded-lg text-muted"
      aria-label="Tutup"
      @click="dismissBanner()"
    >
      <X class="size-4" />
    </button>
  </div>
</template>
