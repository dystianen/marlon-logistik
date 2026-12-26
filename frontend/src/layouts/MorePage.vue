<script setup lang="ts">
import { ChevronRight, LogOut } from 'lucide-vue-next'
import { useRouter } from 'vue-router'
import { useAuth } from '@/features/auth/store'
import PageHeader from '@/shared/ui/PageHeader.vue'
import { MORE } from './nav'

const auth = useAuth()
const router = useRouter()

async function logout() {
  await auth.logout()
  await router.replace('/login')
}
</script>

<template>
  <PageHeader title="Lainnya" :subtitle="auth.user?.email" />
  <ul class="card divide-y divide-line overflow-hidden">
    <li v-for="item in MORE" :key="item.to">
      <RouterLink :to="item.to" class="flex h-14 items-center gap-3 px-4 font-semibold">
        <span class="grid size-9 place-items-center rounded-xl bg-primary-50 text-primary-800">
          <component :is="item.icon" class="size-[18px]" />
        </span>
        <span class="flex-1">{{ item.label }}</span>
        <ChevronRight class="size-4 text-muted" />
      </RouterLink>
    </li>
  </ul>
  <button
    type="button"
    class="card mt-4 flex h-14 w-full items-center gap-3 px-4 font-semibold text-danger"
    @click="logout"
  >
    <span class="grid size-9 place-items-center rounded-xl bg-danger-soft">
      <LogOut class="size-[18px]" />
    </span>
    Keluar
  </button>
</template>
