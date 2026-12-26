<script setup lang="ts">
import { Truck } from 'lucide-vue-next'
import { onBeforeUnmount, onMounted, ref } from 'vue'
import { useRouter } from 'vue-router'
import { useAuth } from '@/features/auth/store'
import NotificationBell from '@/features/notifications/NotificationBell.vue'
import BottomNav from './BottomNav.vue'
import SideNav from './SideNav.vue'

const auth = useAuth()
const router = useRouter()
const scrolled = ref(false)
const onScroll = () => (scrolled.value = window.scrollY > 8)
onMounted(() => window.addEventListener('scroll', onScroll, { passive: true }))
onBeforeUnmount(() => window.removeEventListener('scroll', onScroll))

async function logout() {
  await auth.logout()
  await router.replace('/login')
}
</script>

<template>
  <div class="flex min-h-dvh">
    <SideNav @logout="logout" />
    <div class="min-w-0 flex-1">
      <header
        class="app-topbar sticky top-0 z-30 transition-all"
        :class="
          scrolled ? 'glass !rounded-none !border-x-0 !border-t-0' : 'border-b border-transparent'
        "
      >
        <div class="mx-auto flex h-16 max-w-6xl items-center justify-between px-4 sm:px-6 lg:px-10">
          <RouterLink to="/" class="flex items-center gap-2.5 lg:invisible">
            <span class="hero grid size-9 place-items-center !rounded-xl !shadow-none">
              <Truck class="size-[18px]" />
            </span>
            <span class="text-base font-bold">Armada</span>
          </RouterLink>
          <NotificationBell />
        </div>
      </header>
      <main class="px-4 pt-1 pb-32 sm:px-6 lg:px-10 lg:pb-12">
        <div class="mx-auto max-w-6xl">
          <RouterView v-slot="{ Component, route }">
            <Transition name="page" mode="out-in">
              <component :is="Component" :key="route.path" />
            </Transition>
          </RouterView>
        </div>
      </main>
    </div>
    <BottomNav />
  </div>
</template>
