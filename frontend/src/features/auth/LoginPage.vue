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
import PasswordInput from '@/shared/ui/PasswordInput.vue'
import { useAuth } from './store'

const auth = useAuth()
const router = useRouter()
const route = useRoute()
const { data: config, error: configError } = useAppConfig()
const error = ref<string | null>(null)
const email = ref('')
const password = ref('')
const busy = ref(false)

/** The DO lifecycle, drawn as the stops of a route. */
const stops = ['Dibuat', 'Berangkat', 'Diterima', 'Lunas']

watch(configError, (e) => {
  if (e) error.value = e instanceof ApiError ? e.message : 'Gagal memuat halaman'
})

async function signIn() {
  busy.value = true
  error.value = null
  try {
    auth.setUser(
      await api<User>('POST', '/auth/login', { email: email.value, password: password.value }),
    )
    const next = typeof route.query.next === 'string' ? route.query.next : '/'
    await router.replace(next.startsWith('/') ? next : '/')
  } catch (e) {
    password.value = ''
    error.value = e instanceof ApiError ? e.message : 'Gagal masuk'
  } finally {
    busy.value = false
  }
}
</script>

<template>
  <div class="min-h-dvh bg-bg pb-12 lg:pb-0">
    <div class="band text-white lg:flex lg:min-h-dvh lg:items-center">
      <div
        class="mx-auto grid w-full max-w-5xl gap-10 px-6 pt-10 pb-24 lg:grid-cols-[1fr_380px] lg:items-center lg:gap-16 lg:py-16"
      >
        <header>
          <div class="flex items-center gap-2.5 text-sm font-medium text-white/80">
            <span class="grid size-9 place-items-center rounded-xl bg-white/10">
              <Truck class="size-5" :stroke-width="1.75" />
            </span>
            Pembukuan angkutan
          </div>
          <h1
            class="mt-8 max-w-[14ch] text-[34px] leading-[1.08] font-bold tracking-[-0.01em] lg:text-[52px]"
          >
            {{ config?.businessName || 'Armada' }}
          </h1>
          <p class="mt-4 max-w-[38ch] text-[15px] leading-relaxed text-white/70">
            Catat DO, penerimaan, dan biaya truk. Laba tiap perjalanan terhitung sendiri.
          </p>

          <ol class="route mt-12 lg:mt-16" aria-label="Alur DO">
            <li v-for="(s, i) in stops" :key="s" class="stop" :style="{ '--i': i }">
              <span class="dot" />
              <span class="mt-3 block text-xs text-white/70 lg:text-[13px]">{{ s }}</span>
            </li>
            <span class="truck" aria-hidden="true">
              <Truck class="size-6" :stroke-width="1.75" />
            </span>
          </ol>
        </header>

        <main
          class="card -mb-40 self-start p-6 text-ink shadow-[var(--shadow-float)] lg:mb-0 lg:p-8"
        >
          <h2 class="text-xl font-bold">Masuk</h2>
          <p class="mt-1 text-sm text-muted">Pakai email dan password yang sudah terdaftar.</p>
          <form class="mt-6 flex flex-col gap-4" @submit.prevent="signIn">
            <FormAlert :message="error" />
            <AppInput
              v-model="email"
              label="Email"
              type="email"
              inputmode="email"
              autocomplete="username"
              placeholder="nama@contoh.com"
              required
            />
            <PasswordInput
              v-model="password"
              label="Password"
              autocomplete="current-password"
              required
            />
            <AppButton type="submit" size="lg" block :loading="busy" class="mt-1">Masuk</AppButton>
          </form>
          <p class="mt-6 border-t border-line pt-4 text-xs leading-relaxed text-muted">
            Lupa password atau belum terdaftar? Minta pemilik atau admin mengaturnya di menu
            Pengaturan.
          </p>
        </main>
      </div>
    </div>
  </div>
</template>

<style scoped>
.band {
  background: linear-gradient(160deg, var(--color-primary-900) 0%, var(--color-primary-950) 100%);
}

/* Route: a dashed road with four stops; the truck drives it once on load. */
.route {
  --run: 2.4s;
  position: relative;
  display: grid;
  grid-template-columns: repeat(4, 1fr);
  max-width: 520px;
}
.route::before,
.route::after {
  content: '';
  position: absolute;
  top: 5px;
  left: 6px;
  right: calc(25% - 6px);
  height: 2px;
  border-radius: 2px;
}
.route::before {
  background: repeating-linear-gradient(
    90deg,
    rgb(255 255 255 / 0.28) 0 10px,
    transparent 10px 18px
  );
}
.route::after {
  background: var(--color-primary-300);
  transform-origin: left;
  animation: drive var(--run) var(--ease-out) 0.3s both;
}
.dot {
  position: relative;
  z-index: 1;
  display: block;
  width: 12px;
  height: 12px;
  border-radius: 9999px;
  background: var(--color-primary-950);
  box-shadow: inset 0 0 0 2px rgb(255 255 255 / 0.35);
  animation: reach 0.2s ease-out both;
  animation-delay: calc(0.3s + var(--run) * var(--i) / 3);
}
.truck {
  position: absolute;
  top: -34px;
  left: -4px;
  color: white;
  animation: truck var(--run) var(--ease-out) 0.3s both;
}

@keyframes drive {
  from {
    transform: scaleX(0);
  }
  to {
    transform: scaleX(1);
  }
}
@keyframes truck {
  from {
    left: -4px;
  }
  to {
    left: calc(75% - 4px);
  }
}
@keyframes reach {
  to {
    background: var(--color-primary-300);
    box-shadow: 0 0 0 4px rgb(127 201 192 / 0.2);
  }
}

@media (prefers-reduced-motion: reduce) {
  .route::after,
  .truck,
  .dot {
    animation-duration: 0s;
    animation-delay: 0s;
  }
}
</style>
