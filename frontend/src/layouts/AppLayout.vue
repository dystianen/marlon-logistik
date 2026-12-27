<script setup lang="ts">
import { onBeforeUnmount, onMounted, ref } from 'vue'
import { useRouter } from 'vue-router'
import { useAuth } from '@/features/auth/store'
import NotificationBell from '@/features/notifications/NotificationBell.vue'
import truckPhoto from '@/assets/login-truck.jpg'
import { useBusinessName } from '@/shared/api/useAppConfig'
import AppLogo from '@/shared/ui/AppLogo.vue'
import ThemeToggle from '@/shared/ui/ThemeToggle.vue'
import BottomNav from './BottomNav.vue'
import PageView from './PageView.vue'
import SideNav from './SideNav.vue'
import { useSidebar } from './useSidebar'

const auth = useAuth()
const router = useRouter()
const scrolled = ref(false)
const businessName = useBusinessName()
const sidebar = useSidebar()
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
    <!-- Same truck photo as the login page, under a warm dark shade so light text stays readable. -->
    <img
      :src="truckPhoto"
      alt=""
      aria-hidden="true"
      class="app-photo pointer-events-none fixed inset-0 -z-20 size-full object-cover print:hidden"
    />
    <div class="app-wash pointer-events-none fixed inset-0 -z-10 print:hidden" aria-hidden="true" />
    <SideNav @logout="logout" />
    <!-- Room for the floating sidebar (lg and up). -->
    <div
      class="min-w-0 flex-1 transition-[padding] duration-(--duration-base) ease-out"
      :class="sidebar.expanded.value ? 'lg:pl-[272px]' : 'lg:pl-[104px]'"
    >
      <!-- Phones and tablets: a full-width glass bar stuck to the top (the bottom nav
           already floats). Desktop: a small floating pill of actions on the right,
           since the sidebar carries the logo. -->
      <header class="app-topbar sticky top-0 z-30 lg:px-10 lg:pt-4">
        <div class="mx-auto flex max-w-6xl justify-end">
          <div
            class="glass flex h-16 w-full items-center justify-between gap-3 px-4 transition-shadow duration-(--duration-base) max-lg:!rounded-none max-lg:!border-x-0 max-lg:!border-t-0 sm:px-6 lg:h-14 lg:w-fit lg:rounded-[22px] lg:pr-2 lg:pl-2"
            :class="scrolled && 'shadow-[var(--shadow-float)]'"
          >
            <RouterLink to="/" class="flex min-w-0 items-center gap-2.5 lg:hidden">
              <span class="hero grid size-9 shrink-0 place-items-center !rounded-xl !shadow-none">
                <AppLogo class="w-[30px]" />
              </span>
              <span class="truncate text-base font-bold">{{ businessName }}</span>
            </RouterLink>
            <div class="flex items-center gap-2">
              <ThemeToggle />
              <NotificationBell />
            </div>
          </div>
        </div>
      </header>
      <main class="px-4 pt-4 pb-32 sm:px-6 lg:px-10 lg:pb-12">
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
  filter: var(--photo-filter);
  transform: scale(1.03); /* hides the blurred edge */
}
/* Shade over the photo (theme colours in main.css), denser at the top where text sits. */
.app-wash {
  background:
    linear-gradient(180deg, var(--wash-top) 0%, var(--wash-mid) 45%, var(--wash-bottom) 100%),
    radial-gradient(ellipse 120% 100% at 50% 40%, transparent 45%, var(--wash-edge) 100%);
}
</style>
