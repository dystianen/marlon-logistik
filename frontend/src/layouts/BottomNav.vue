<script setup lang="ts">
import { useRoute } from 'vue-router'
import { BOTTOM, isActive } from './nav'

const route = useRoute()
</script>

<template>
  <nav
    class="pb-safe fixed inset-x-0 bottom-0 z-40 border-t border-line/70 bg-surface/95 backdrop-blur lg:hidden"
  >
    <ul class="mx-auto grid max-w-lg grid-cols-5">
      <li v-for="item in BOTTOM" :key="item.to">
        <RouterLink
          :to="item.to"
          class="flex h-16 flex-col items-center justify-center gap-1 text-[11px] font-semibold"
          :class="isActive(item.to, route.path) ? 'text-primary-900' : 'text-muted'"
        >
          <span
            class="grid h-7 w-12 place-items-center rounded-full transition"
            :class="isActive(item.to, route.path) && 'bg-primary-100'"
          >
            <component :is="item.icon" class="size-[20px]" />
          </span>
          {{ item.label }}
        </RouterLink>
      </li>
    </ul>
  </nav>
</template>
