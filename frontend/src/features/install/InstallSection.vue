<script setup lang="ts">
import { CircleCheck, Download, Share } from 'lucide-vue-next'
import AppButton from '@/shared/ui/AppButton.vue'
import { useInstall } from './useInstall'

const { installed, canPrompt, ios, install } = useInstall()
</script>

<template>
  <section class="card p-4 lg:p-5">
    <h2 class="font-bold">Install aplikasi</h2>
    <p class="mb-4 text-sm text-muted">
      Pasang Armada di layar utama supaya terbuka seperti aplikasi biasa, tanpa address bar.
    </p>
    <p v-if="installed" class="inline-flex items-center gap-2 text-sm font-semibold text-success">
      <CircleCheck class="size-4" /> Sudah terpasang di perangkat ini
    </p>
    <AppButton v-else-if="canPrompt" @click="install()">
      <Download class="size-4" /> Install aplikasi
    </AppButton>
    <div v-else-if="ios" class="flex items-start gap-3 rounded-xl bg-bg p-3 text-sm">
      <Share class="mt-0.5 size-5 shrink-0 text-primary-700" />
      <p>
        Di Safari, ketuk <strong>Bagikan</strong>, lalu pilih
        <strong>Tambah ke Layar Utama</strong>.
      </p>
    </div>
    <p v-else class="rounded-xl bg-bg p-3 text-sm">
      Buka menu browser (<strong>⋮</strong>), lalu pilih <strong>Instal aplikasi</strong> atau
      <strong>Tambahkan ke layar utama</strong>.
    </p>
  </section>
</template>
