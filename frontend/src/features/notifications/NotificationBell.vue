<script setup lang="ts">
import {
  Bell,
  CalendarClock,
  CheckCheck,
  FileText,
  HandCoins,
  TriangleAlert,
  Truck,
} from 'lucide-vue-next'
import { computed, ref } from 'vue'
import { useRouter } from 'vue-router'
import { relativeTime } from '@/shared/lib/relativeTime'
import Modal from '@/shared/ui/Modal.vue'
import { type AppNotification, useNotificationMutations, useNotifications } from './api'
import { usePush } from './usePush'

const router = useRouter()
const { data } = useNotifications()
const { markRead, markAllRead } = useNotificationMutations()
const open = ref(false)
const push = usePush()

const unread = computed(() => data.value?.unread ?? 0)
const badge = computed(() => (unread.value > 9 ? '9+' : String(unread.value)))

const ICONS = {
  activity: FileText,
  shortage: TriangleAlert,
  tax_due: CalendarClock,
  order_stuck: Truck,
  receivable_old: HandCoins,
} as const
const iconFor = (k: string) => ICONS[k as keyof typeof ICONS] ?? Bell

function tone(kind: string) {
  if (kind === 'shortage' || kind === 'order_stuck') return 'bg-danger-soft text-danger'
  if (kind === 'tax_due' || kind === 'receivable_old') return 'bg-warning-soft text-warning'
  return 'bg-primary-50 text-primary-800'
}

async function openItem(n: AppNotification) {
  open.value = false
  if (!n.readAt) markRead.mutate(n.id)
  await router.push(n.url)
}
</script>

<template>
  <button
    type="button"
    aria-label="Notifikasi"
    class="glass relative grid size-10 place-items-center rounded-2xl text-ink transition hover:bg-white"
    @click="open = true"
  >
    <Bell class="size-5" />
    <span
      v-if="unread > 0"
      data-test="badge"
      class="absolute -top-1 -right-1 grid h-5 min-w-5 place-items-center rounded-full bg-danger px-1 text-[10px] font-bold text-white ring-2 ring-white"
    >
      {{ badge }}
    </span>
  </button>

  <Modal v-model="open" title="Notifikasi">
    <div class="-mt-1 mb-2 flex items-center justify-between gap-3">
      <p class="text-sm text-muted">
        {{ unread ? `${unread} belum dibaca` : 'Semua sudah dibaca' }}
      </p>
      <button
        v-if="unread"
        type="button"
        class="inline-flex items-center gap-1.5 text-sm font-semibold text-primary-700"
        @click="markAllRead.mutate()"
      >
        <CheckCheck class="size-4" />Tandai semua dibaca
      </button>
    </div>
    <div
      v-if="push.supported.value && !push.enabled.value"
      class="mb-3 flex items-center gap-3 rounded-2xl bg-primary-50 p-3"
    >
      <p class="flex-1 text-sm text-primary-900">Dapatkan notifikasi ini di layar HP.</p>
      <button
        type="button"
        class="rounded-full bg-primary-900 px-3.5 py-2 text-xs font-semibold text-white"
        :disabled="push.busy.value"
        @click="push.enable()"
      >
        Aktifkan
      </button>
    </div>
    <p v-if="push.error.value" class="mb-3 text-sm text-danger">{{ push.error.value }}</p>
    <p v-if="!data?.items.length" class="py-10 text-center text-sm text-muted">
      Belum ada notifikasi.
    </p>
    <ul class="-mx-2 flex flex-col">
      <li v-for="n in data?.items" :key="n.id">
        <button
          type="button"
          class="flex w-full items-start gap-3 rounded-2xl px-2 py-3 text-left transition hover:bg-bg"
          @click="openItem(n)"
        >
          <span class="grid size-10 shrink-0 place-items-center rounded-xl" :class="tone(n.kind)">
            <component :is="iconFor(n.kind)" class="size-[18px]" />
          </span>
          <span class="min-w-0 flex-1">
            <span class="flex items-start gap-2">
              <span class="flex-1 text-sm font-semibold" :class="n.readAt && 'text-ink/60'">
                {{ n.title }}
              </span>
              <span v-if="!n.readAt" class="mt-1.5 size-2 shrink-0 rounded-full bg-primary-600" />
            </span>
            <span class="block text-sm text-ink/70">{{ n.body }}</span>
            <span class="mt-0.5 block text-xs text-muted">{{ relativeTime(n.createdAt) }}</span>
          </span>
        </button>
      </li>
    </ul>
  </Modal>
</template>
