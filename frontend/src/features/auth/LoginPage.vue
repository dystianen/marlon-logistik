<script setup lang="ts">
import { Truck } from 'lucide-vue-next'
import { ref, watch } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { api, ApiError } from '@/shared/api/client'
import { useAppConfig } from '@/shared/api/useAppConfig'
import type { User } from '@/shared/api/types'
import AppButton from '@/shared/ui/AppButton.vue'
import AppInput from '@/shared/ui/AppInput.vue'
import FormAlert from '@/shared/ui/FormAlert.vue'
import GoogleSignInButton from './components/GoogleSignInButton.vue'
import { useAuth } from './store'

const auth = useAuth()
const router = useRouter()
const route = useRoute()
const { data: config, error: configError } = useAppConfig()
const error = ref<string | null>(null)
const devEmail = ref('')
const busy = ref(false)

watch(configError, (e) => {
  if (e) error.value = e instanceof ApiError ? e.message : 'Gagal memuat halaman'
})

async function signIn(path: string, body: unknown) {
  busy.value = true
  error.value = null
  try {
    auth.setUser(await api<User>('POST', path, body))
    const next = typeof route.query.next === 'string' ? route.query.next : '/'
    await router.replace(next.startsWith('/') ? next : '/')
  } catch (e) {
    error.value = e instanceof ApiError ? e.message : 'Gagal masuk'
  } finally {
    busy.value = false
  }
}
</script>

<template>
  <div class="relative flex min-h-dvh flex-col overflow-hidden lg:flex-row">
    <section
      class="hero relative flex flex-col justify-end !rounded-none px-6 pt-16 pb-10 lg:w-[46%] lg:p-14"
    >
      <div class="absolute -top-24 -right-24 size-72 rounded-full bg-white/5" />
      <div class="absolute top-24 -left-16 size-44 rounded-full bg-white/5" />
      <div class="relative">
        <div
          class="mb-6 grid size-14 place-items-center rounded-2xl bg-white/12 ring-1 ring-white/20"
        >
          <Truck class="size-7" />
        </div>
        <h1 class="text-[32px] leading-[1.1] font-bold lg:text-[44px]">
          {{ config?.businessName || 'Armada' }}
        </h1>
        <p class="mt-3 max-w-sm text-[15px] text-white/75">
          Catat DO, penerimaan, biaya truk, dan lihat laba usaha angkutan Anda di satu tempat.
        </p>
      </div>
    </section>
    <section class="flex flex-1 items-start justify-center px-6 py-10 lg:items-center">
      <div class="w-full max-w-sm">
        <h2 class="text-xl font-bold">Masuk</h2>
        <p class="mt-1 mb-6 text-sm text-muted">Gunakan akun Google yang sudah didaftarkan.</p>
        <div class="flex flex-col gap-4">
          <FormAlert :message="error" />
          <GoogleSignInButton
            v-if="config?.googleClientId"
            :client-id="config.googleClientId"
            @credential="(c) => signIn('/auth/google', { credential: c })"
            @error="error = 'Tombol Google gagal dimuat. Periksa koneksi.'"
          />
          <form
            v-if="config?.devLogin"
            class="flex flex-col gap-3 rounded-2xl border border-dashed border-line p-4"
            @submit.prevent="signIn('/auth/dev-login', { email: devEmail })"
          >
            <p class="text-xs font-semibold tracking-wide text-muted uppercase">
              Mode pengembangan
            </p>
            <AppInput v-model="devEmail" type="email" placeholder="email@contoh.com" required />
            <AppButton type="submit" variant="secondary" :loading="busy"
              >Masuk dengan email</AppButton
            >
          </form>
        </div>
      </div>
    </section>
  </div>
</template>
