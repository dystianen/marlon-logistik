<script setup lang="ts">
import { useRouter } from 'vue-router'
import { useAuth } from '@/features/auth/store'
import BottomNav from './BottomNav.vue'
import SideNav from './SideNav.vue'

const auth = useAuth()
const router = useRouter()

async function logout() {
  await auth.logout()
  await router.replace('/login')
}
</script>

<template>
  <div class="flex min-h-dvh">
    <SideNav @logout="logout" />
    <main class="min-w-0 flex-1 px-4 pt-5 pb-28 sm:px-6 lg:px-10 lg:pt-8 lg:pb-12">
      <div class="mx-auto max-w-6xl">
        <RouterView />
      </div>
    </main>
    <BottomNav />
  </div>
</template>
