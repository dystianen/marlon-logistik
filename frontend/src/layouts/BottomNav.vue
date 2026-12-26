<script setup lang="ts">
import { computed } from 'vue'
import { useRoute } from 'vue-router'
import { navIndicatorStyle } from '@/shared/lib/motion'
import { BOTTOM, isActive } from './nav'

const route = useRoute()
const active = computed(() => BOTTOM.findIndex((i) => isActive(i.to, route.path)))
</script>

<template>
  <nav
    class="glass fixed inset-x-3 z-40 mx-auto max-w-lg rounded-[22px] lg:hidden"
    style="bottom: max(env(safe-area-inset-bottom), 12px)"
  >
    <ul class="relative grid grid-cols-5">
      <!-- Sliding pill behind the active item. -->
      <li
        aria-hidden="true"
        class="pointer-events-none absolute top-[9px] left-0 flex justify-center transition-all duration-[360ms] ease-[cubic-bezier(.34,1.56,.64,1)]"
        :style="navIndicatorStyle(active, BOTTOM.length)"
      >
        <span class="h-7 w-11 rounded-xl bg-primary-900" />
      </li>
      <li v-for="item in BOTTOM" :key="item.to">
        <RouterLink
          :to="item.to"
          class="press relative flex h-16 flex-col items-center justify-center gap-1 text-[11px] font-semibold"
          :class="isActive(item.to, route.path) ? 'text-primary-900' : 'text-muted'"
        >
          <span
            class="grid h-7 w-11 place-items-center rounded-xl transition-colors duration-200"
            :class="isActive(item.to, route.path) && 'text-white'"
          >
            <component :is="item.icon" class="size-[19px]" />
          </span>
          {{ item.label }}
        </RouterLink>
      </li>
    </ul>
  </nav>
</template>
