<script setup lang="ts">
import { onBeforeUnmount, onMounted, ref } from 'vue'
import { useRouter } from 'vue-router'
import { useAuth } from '@/features/auth/store'
import NotificationBell from '@/features/notifications/NotificationBell.vue'
import truckPhoto from '@/assets/login-truck.jpg'
import { useBusinessName } from '@/shared/api/useAppConfig'
import AppLogo from '@/shared/ui/AppLogo.vue'
import BottomNav from './BottomNav.vue'
import PageView from './PageView.vue'
import SideNav from './SideNav.vue'

const auth = useAuth()
const router = useRouter()
const scrolled = ref(false)
const businessName = useBusinessName()
const onScroll = () => (scrolled.value = window.scrollY > 8)
onMounted(() => window.addEventListener('scroll', onScroll, { passive: true }))
onBeforeUnmount(() => window.removeEventListener('scroll', onScroll))

async function logout() {
  await auth.logout()
  await router.replace('/login')
}
</script>

<template>
  <div class="relative isolate flex min-h-dvh">
    <!-- Same truck photo as the login page, washed out so content stays readable. -->
    <img
      :src="truckPhoto"
      alt=""
      aria-hidden="true"
      class="app-photo pointer-events-none fixed inset-0 -z-20 size-full object-cover print:hidden"
    />
    <div class="app-wash pointer-events-none fixed inset-0 -z-10 print:hidden" aria-hidden="true" />
    <SideNav @logout="logout" />
    <div class="min-w-0 flex-1">
      <header
        class="app-topbar sticky top-0 z-30 transition-all"
        :class="
          scrolled ? 'glass !rounded-none !border-x-0 !border-t-0' : 'border-b border-transparent'
        "
      >
        <div class="mx-auto flex h-16 max-w-6xl items-center justify-between px-4 sm:px-6 lg:px-10">
          <RouterLink to="/" class="flex min-w-0 items-center gap-2.5 lg:invisible">
            <span class="hero grid size-9 shrink-0 place-items-center !rounded-xl !shadow-none">
              <AppLogo class="w-[30px]" />
            </span>
            <span class="truncate text-base font-bold">{{ businessName }}</span>
          </RouterLink>
          <NotificationBell />
        </div>
      </header>
      <main class="px-4 pt-1 pb-32 sm:px-6 lg:px-10 lg:pb-12">
        <div class="mx-auto max-w-6xl">
          <PageView />
        </div>
      </main>
    </div>
    <BottomNav />
  </div>
</template>

<style scoped>
.app-photo {
  object-position: 50% 70%;
  filter: blur(1px);
  transform: scale(1.02); /* hides the blurred edge */
}
.app-wash {
  background: linear-gradient(
    180deg,
    rgb(246 248 248 / 0.86) 0%,
    rgb(238 245 244 / 0.62) 40%,
    rgb(238 245 244 / 0.7) 100%
  );
}
</style>
