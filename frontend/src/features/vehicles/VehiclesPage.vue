<script setup lang="ts">
import { ChevronRight, Plus, Truck } from 'lucide-vue-next'
import { computed, ref } from 'vue'
import { useRouter } from 'vue-router'
import type { Vehicle } from '@/shared/api/types'
import AppButton from '@/shared/ui/AppButton.vue'
import EmptyState from '@/shared/ui/EmptyState.vue'
import PageHeader from '@/shared/ui/PageHeader.vue'
import StatusBadge from '@/shared/ui/StatusBadge.vue'
import { useDueTaxes, useVehicles } from './api'
import VehicleForm from './VehicleForm.vue'

const router = useRouter()
const showAll = ref(false)
const { data, isPending } = useVehicles(() => (showAll.value ? undefined : true))
const { data: due } = useDueTaxes()
const formOpen = ref(false)

const dueByVehicle = computed(() => {
  const m = new Map<number, number>()
  for (const t of due.value ?? []) m.set(t.vehicle.id, (m.get(t.vehicle.id) ?? 0) + 1)
  return m
})

/** Lintas (hauling, carries DOs) and operasional (support vehicles) listed apart. */
const sections = computed(() =>
  [
    { key: 'lintas', title: 'Lintas', hint: 'Truk angkut yang membawa DO' },
    { key: 'operasional', title: 'Operasional', hint: 'Kendaraan penunjang, tanpa DO' },
  ]
    .map((s) => ({ ...s, items: (data.value ?? []).filter((v) => v.category === s.key) }))
    .filter((s) => s.items.length),
)

const subtitle = (v: Vehicle) => [v.kind, v.year].filter(Boolean).join(' · ') || 'Truk'
</script>

<template>
  <PageHeader title="Kendaraan" subtitle="Armada truk, maintenance, dan pajak">
    <template #actions>
      <AppButton @click="formOpen = true"><Plus class="size-4" />Truk</AppButton>
    </template>
  </PageHeader>

  <div class="mb-4 inline-flex rounded-full bg-surface p-1 shadow-[var(--shadow-card)]">
    <button
      v-for="opt in [
        { v: false, l: 'Aktif' },
        { v: true, l: 'Semua' },
      ]"
      :key="opt.l"
      type="button"
      class="h-9 rounded-full px-4 text-sm font-semibold transition"
      :class="showAll === opt.v ? 'bg-primary-900 text-white' : 'text-muted'"
      @click="showAll = opt.v"
    >
      {{ opt.l }}
    </button>
  </div>

  <div v-if="isPending" class="grid grid-cols-1 gap-3 sm:grid-cols-2 xl:grid-cols-3">
    <div v-for="i in 3" :key="i" class="card h-24 animate-pulse" />
  </div>
  <div v-else-if="!data?.length" class="card">
    <EmptyState
      :icon="Truck"
      title="Belum ada truk"
      text="Tambahkan truk pertama untuk mulai mencatat DO."
    >
      <AppButton @click="formOpen = true"><Plus class="size-4" />Tambah truk</AppButton>
    </EmptyState>
  </div>
  <div v-else class="flex flex-col gap-6">
    <section v-for="s in sections" :key="s.key">
      <div class="mb-2.5 px-1">
        <h2 class="flex items-center gap-2 text-base font-bold">
          {{ s.title }}
          <span class="rounded-full bg-primary-100 px-2 py-0.5 text-xs text-accent">
            {{ s.items.length }}
          </span>
        </h2>
        <p class="text-xs text-muted">{{ s.hint }}</p>
      </div>
      <ul class="stagger grid grid-cols-1 gap-3 sm:grid-cols-2 xl:grid-cols-3">
        <li v-for="v in s.items" :key="v.id" class="min-w-0">
          <button
            type="button"
            class="card flex w-full items-center gap-4 p-4 text-left transition hover:-translate-y-0.5"
            @click="router.push(`/vehicles/${v.id}`)"
          >
            <span
              class="grid size-12 shrink-0 place-items-center rounded-2xl"
              :class="v.active ? 'hero !rounded-2xl' : 'bg-bg text-muted'"
            >
              <Truck class="size-6" />
            </span>
            <span class="min-w-0 flex-1">
              <span class="block truncate text-base font-bold tracking-wide">{{ v.plate }}</span>
              <span class="block truncate text-sm text-muted">{{ subtitle(v) }}</span>
              <span class="mt-1.5 flex gap-1.5">
                <StatusBadge v-if="!v.active" tone="neutral" label="Nonaktif" />
                <StatusBadge
                  v-if="dueByVehicle.get(v.id)"
                  tone="warning"
                  :label="`${dueByVehicle.get(v.id)} pajak jatuh tempo`"
                />
              </span>
            </span>
            <ChevronRight class="size-5 text-muted" />
          </button>
        </li>
      </ul>
    </section>
  </div>

  <VehicleForm v-model="formOpen" @saved="(v) => router.push(`/vehicles/${v.id}`)" />
</template>
