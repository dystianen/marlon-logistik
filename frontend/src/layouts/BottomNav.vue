<script setup lang="ts">
import { useRoute } from 'vue-router'
import { BOTTOM, isActive } from './nav'

const route = useRoute()
</script>

<template>
  <nav
    class="glass fixed inset-x-3 z-40 mx-auto max-w-lg rounded-[22px] lg:hidden"
    style="bottom: max(env(safe-area-inset-bottom), 12px)"
  >
    <ul class="grid grid-cols-5">
      <li v-for="item in BOTTOM" :key="item.to">
        <RouterLink
          :to="item.to"
          class="flex h-16 flex-col items-center justify-center gap-1 text-[11px] font-semibold"
          :class="isActive(item.to, route.path) ? 'text-primary-900' : 'text-muted'"
        >
          <span
            class="grid h-7 w-11 place-items-center rounded-xl transition"
            :class="isActive(item.to, route.path) && 'bg-primary-900 text-white'"
          >
            <component :is="item.icon" class="size-[19px]" />
          </span>
          {{ item.label }}
        </RouterLink>
      </li>
    </ul>
  </nav>
</template>
