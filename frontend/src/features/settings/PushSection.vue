<script setup lang="ts">
import { BellOff, BellRing, Smartphone } from 'lucide-vue-next'
import { usePush } from '@/features/notifications/usePush'
import AppButton from '@/shared/ui/AppButton.vue'
import FormAlert from '@/shared/ui/FormAlert.vue'

const push = usePush()
</script>

<template>
  <section class="card p-4 lg:p-5">
    <h2 class="font-bold">Notifikasi di HP</h2>
    <p class="mb-4 text-sm text-muted">
      Pajak jatuh tempo, DO yang belum diterima, piutang lama, dan aktivitas pengguna lain muncul di
      layar perangkat ini walaupun Armada tidak sedang dibuka.
    </p>
    <FormAlert :message="push.error.value" class="mb-3" />
    <div v-if="push.needsInstall.value" class="flex items-start gap-3 rounded-xl bg-bg p-3 text-sm">
      <Smartphone class="mt-0.5 size-5 shrink-0 text-primary-700" />
      <p>
        Di iPhone, tambahkan Armada ke Layar Utama dulu (<strong
          >Bagikan → Tambah ke Layar Utama</strong
        >), lalu buka Armada dari ikon itu dan aktifkan di sini.
      </p>
    </div>
    <p v-else-if="!push.supported.value" class="rounded-xl bg-bg p-3 text-sm text-muted">
      Notifikasi HP belum tersedia di server atau browser ini. Lonceng di aplikasi tetap jalan.
    </p>
    <div v-else class="flex flex-wrap items-center gap-3">
      <span
        class="inline-flex items-center gap-2 text-sm font-semibold"
        :class="push.enabled.value ? 'text-success' : 'text-muted'"
      >
        <BellRing v-if="push.enabled.value" class="size-4" />
        <BellOff v-else class="size-4" />
        {{ push.enabled.value ? 'Aktif di perangkat ini' : 'Belum aktif di perangkat ini' }}
      </span>
      <AppButton v-if="!push.enabled.value" :loading="push.busy.value" @click="push.enable()">
        Aktifkan notifikasi di perangkat ini
      </AppButton>
      <AppButton v-else variant="secondary" :loading="push.busy.value" @click="push.disable()">
        Matikan
      </AppButton>
    </div>
  </section>
</template>
