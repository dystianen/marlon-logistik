<script setup lang="ts">
import { LogOut, PanelLeftClose, PanelLeftOpen } from 'lucide-vue-next'
import { nextTick, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { useRoute } from 'vue-router'
import { useAuth } from '@/features/auth/store'
import { useBusinessName } from '@/shared/api/useAppConfig'
import AppLogo from '@/shared/ui/AppLogo.vue'
import { isActive, SIDEBAR } from './nav'
import { useSidebar } from './useSidebar'

/** Floating glass rail (like cash-tracker): one white pill slides to the active item. */
const emit = defineEmits<{ logout: [] }>()
const route = useRoute()
const auth = useAuth()
const businessName = useBusinessName()
const { expanded, toggle } = useSidebar()

const main = SIDEBAR.filter((i) => i.to !== '/settings')
const settings = SIDEBAR.find((i) => i.to === '/settings')!

const rail = ref<HTMLElement | null>(null)
/** Box of the active item; null hides the pill. */
const pill = ref<{ x: number; y: number; w: number; h: number } | null>(null)
/** The pill only animates after its first placement, so it never slides in from the top. */
const ready = ref(false)

function place() {
  const el = rail.value?.querySelector<HTMLElement>('[data-rail-item][aria-current="page"]')
  pill.value = el
    ? { x: el.offsetLeft, y: el.offsetTop, w: el.offsetWidth, h: el.offsetHeight }
    : null
}

let observer: ResizeObserver | null = null
onMounted(() => {
  place()
  requestAnimationFrame(() => (ready.value = true))
  // Items move when the rail resizes (window height, expand/collapse): follow them.
  if (typeof ResizeObserver === 'function' && rail.value) {
    observer = new ResizeObserver(place)
    observer.observe(rail.value)
  }
})
onBeforeUnmount(() => observer?.disconnect())
watch(
  () => route.path,
  () => nextTick(place),
)

const itemClass = (to: string) => [
  'rail-item',
  isActive(to, route.path) ? 'text-primary-950' : 'text-muted hover:bg-white/8 hover:text-ink',
]
const initial = () => (auth.user?.name ?? auth.user?.email ?? '?').slice(0, 1).toUpperCase()
</script>

<template>
  <nav
    ref="rail"
    :class="['rail glass', expanded && 'is-expanded']"
    aria-label="Menu utama"
    data-test="sidebar"
  >
    <span
      :class="['rail-pill', ready && 'is-ready', !pill && 'opacity-0']"
      :style="
        pill
          ? {
              transform: `translate3d(${pill.x}px, ${pill.y}px, 0)`,
              width: `${pill.w}px`,
              height: `${pill.h}px`,
            }
          : undefined
      "
      aria-hidden="true"
    />

    <RouterLink to="/" class="rail-brand" aria-label="Beranda">
      <span class="hero grid size-11 shrink-0 place-items-center !rounded-[14px] !shadow-none">
        <AppLogo class="w-8" />
      </span>
      <span
        class="rail-label line-clamp-2 text-[15px] leading-tight font-bold"
        :title="businessName"
      >
        {{ businessName }}
      </span>
    </RouterLink>

    <ul class="rail-list flex-1">
      <li v-for="item in main" :key="item.to">
        <RouterLink
          :to="item.to"
          :aria-label="item.label"
          :aria-current="isActive(item.to, route.path) ? 'page' : undefined"
          data-rail-item
          :class="itemClass(item.to)"
        >
          <component :is="item.icon" class="shrink-0" :size="20" :stroke-width="1.75" />
          <span class="rail-label">{{ item.label }}</span>
          <span class="rail-tip" aria-hidden="true">{{ item.label }}</span>
        </RouterLink>
      </li>
    </ul>

    <div class="rail-list rail-bottom">
      <RouterLink
        :to="settings.to"
        :aria-label="settings.label"
        :aria-current="isActive(settings.to, route.path) ? 'page' : undefined"
        data-rail-item
        :class="itemClass(settings.to)"
      >
        <component :is="settings.icon" class="shrink-0" :size="20" :stroke-width="1.75" />
        <span class="rail-label">{{ settings.label }}</span>
        <span class="rail-tip" aria-hidden="true">{{ settings.label }}</span>
      </RouterLink>
      <div class="rail-user" :title="auth.user?.email">
        <span
          class="grid size-9 shrink-0 place-items-center rounded-full bg-primary-100 text-sm font-bold text-accent"
        >
          {{ initial() }}
        </span>
        <span class="rail-label min-w-0">
          <span class="block truncate text-sm font-semibold">{{
            auth.user?.name ?? 'Pengguna'
          }}</span>
          <span class="block truncate text-xs text-muted">
            {{ auth.isAdmin ? 'Admin' : 'Staf' }} · {{ auth.user?.email }}
          </span>
        </span>
      </div>
      <button
        type="button"
        aria-label="Keluar"
        class="rail-item text-muted hover:bg-white/8 hover:text-danger"
        @click="emit('logout')"
      >
        <LogOut class="shrink-0" :size="20" :stroke-width="1.75" />
        <span class="rail-label">Keluar</span>
        <span class="rail-tip" aria-hidden="true">Keluar</span>
      </button>
      <button
        type="button"
        :aria-label="expanded ? 'Ciutkan menu' : 'Lebarkan menu'"
        :aria-expanded="expanded"
        class="rail-item text-muted/80 hover:bg-white/8 hover:text-ink"
        data-test="sidebar-toggle"
        @click="toggle"
      >
        <component
          :is="expanded ? PanelLeftClose : PanelLeftOpen"
          class="shrink-0"
          :size="20"
          :stroke-width="1.75"
        />
        <span class="rail-label">Ciutkan</span>
        <span class="rail-tip" aria-hidden="true">Lebarkan</span>
      </button>
    </div>
  </nav>
</template>

<style scoped>
@reference '@/styles/main.css';

.rail {
  @apply fixed top-4 bottom-4 left-4 z-40 hidden w-[72px] flex-col items-center rounded-[28px] py-4 lg:flex;
  transition: width var(--duration-base) var(--ease-out);
}
.rail-brand {
  @apply mb-6 flex shrink-0 items-center gap-3;
}
.rail-list {
  @apply flex flex-col items-center gap-1.5;
}
.rail-item {
  @apply relative z-[1] flex size-12 shrink-0 items-center justify-center rounded-2xl transition-colors;
}
.rail-user {
  @apply my-1 flex size-12 items-center justify-center gap-3;
}
.rail-label {
  @apply hidden truncate text-sm font-medium;
}

/* Short windows: tighten the rail instead of letting the bottom items spill out. */
@media (max-height: 760px) {
  .rail {
    @apply py-3;
  }
  .rail-brand {
    @apply mb-3;
  }
  .rail-list {
    @apply gap-1;
  }
  .rail-item {
    @apply size-10;
  }
}
@media (max-height: 600px) {
  .rail {
    @apply overflow-y-auto;
  }
}

.rail.is-expanded {
  @apply w-60 items-stretch px-3;
}
.rail.is-expanded .rail-brand {
  @apply px-1;
}
.rail.is-expanded .rail-list {
  @apply items-stretch;
}
.rail.is-expanded .rail-item {
  @apply w-full justify-start gap-3 px-3.5;
}
.rail.is-expanded .rail-user {
  @apply w-full justify-start rounded-2xl bg-white/6 px-2.5;
}
.rail.is-expanded .rail-label {
  @apply block;
}
.rail.is-expanded .rail-tip {
  @apply hidden;
}

/* One white tile slides between items (spring); the active icon turns dark on it. */
.rail-pill {
  @apply pointer-events-none absolute top-0 left-0 size-12 rounded-2xl bg-white;
  box-shadow: 0 6px 18px -6px rgb(0 0 0 / 0.45);
  transition: opacity var(--duration-fast) var(--ease-out);
}
.rail-pill.is-ready {
  transition:
    transform var(--duration-slow) var(--ease-spring),
    width var(--duration-base) var(--ease-out),
    height var(--duration-base) var(--ease-out),
    opacity var(--duration-fast) var(--ease-out);
}

.rail-tip {
  @apply pointer-events-none absolute top-1/2 left-full ml-4 -translate-x-1 -translate-y-1/2 rounded-full bg-surface px-3 py-1.5 text-[13px] font-medium whitespace-nowrap text-ink opacity-0 shadow-[var(--shadow-float)] transition duration-(--duration-fast) ease-out;
}
.rail-item:hover .rail-tip,
.rail-item:focus-visible .rail-tip {
  @apply translate-x-0 opacity-100;
}
</style>
