<script setup lang="ts">
import { LogOut } from 'lucide-vue-next'
import AppLogo from '@/shared/ui/AppLogo.vue'
import { useRoute } from 'vue-router'
import { useAuth } from '@/features/auth/store'
import { useBusinessName } from '@/shared/api/useAppConfig'
import { isActive, SIDEBAR } from './nav'

const route = useRoute()
const auth = useAuth()
const businessName = useBusinessName()
const emit = defineEmits<{ logout: [] }>()
</script>

<template>
  <aside
    class="sticky top-0 hidden h-dvh w-64 shrink-0 flex-col glass !rounded-none border-r !border-y-0 !border-l-0 px-4 py-6 lg:flex"
  >
    <div class="mb-8 flex items-center gap-3 px-2">
      <div class="hero grid size-10 shrink-0 place-items-center !rounded-xl">
        <AppLogo class="w-8" />
      </div>
      <span class="line-clamp-2 min-w-0 text-base leading-tight font-bold" :title="businessName">{{
        businessName
      }}</span>
    </div>
    <ul class="flex flex-1 flex-col gap-1">
      <li v-for="item in SIDEBAR" :key="item.to">
        <RouterLink
          :to="item.to"
          class="flex h-11 items-center gap-3 rounded-xl px-3 text-sm font-semibold transition"
          :class="
            isActive(item.to, route.path)
              ? 'bg-primary-900 text-white'
              : 'text-ink/70 hover:bg-primary-50 hover:text-ink'
          "
        >
          <component :is="item.icon" class="size-[18px]" />
          {{ item.label }}
        </RouterLink>
      </li>
    </ul>
    <div class="mt-4 flex items-center gap-3 rounded-xl bg-bg p-3">
      <div
        class="grid size-9 shrink-0 place-items-center rounded-full bg-primary-100 text-sm font-bold text-primary-900"
      >
        {{ (auth.user?.name ?? auth.user?.email ?? '?').slice(0, 1).toUpperCase() }}
      </div>
      <div class="min-w-0 flex-1">
        <p class="truncate text-sm font-semibold">{{ auth.user?.name ?? 'Pengguna' }}</p>
        <p class="truncate text-xs text-muted">{{ auth.user?.email }}</p>
      </div>
      <button
        type="button"
        class="grid size-8 place-items-center rounded-full text-muted hover:bg-surface hover:text-danger"
        aria-label="Keluar"
        @click="emit('logout')"
      >
        <LogOut class="size-4" />
      </button>
    </div>
  </aside>
</template>
