<script setup lang="ts">
import { useInfiniteQuery } from '@tanstack/vue-query'
import { ChevronDown, History } from 'lucide-vue-next'
import { computed, ref } from 'vue'
import { api, withQuery } from '@/shared/api/client'
import type { AuditEntry } from '@/shared/api/types'
import { formatDateTime } from '@/shared/lib/date'
import {
  actionLabel,
  changedFields,
  describeValue,
  ENTITY_OPTIONS,
  entityInSentence,
  fieldLabel,
  recordName,
} from '@/shared/lib/diff'
import AppButton from '@/shared/ui/AppButton.vue'
import AppSelect from '@/shared/ui/AppSelect.vue'
import EmptyState from '@/shared/ui/EmptyState.vue'
import PageHeader from '@/shared/ui/PageHeader.vue'

const PAGE = 30
const entity = ref<string | null>(null)
const expanded = ref<Set<number>>(new Set())

const { data, fetchNextPage, hasNextPage, isFetchingNextPage, isPending } = useInfiniteQuery({
  queryKey: computed(() => ['audit', entity.value]),
  initialPageParam: null as number | null,
  queryFn: ({ pageParam }) =>
    api<AuditEntry[]>(
      'GET',
      withQuery('/audit', { entity: entity.value, before: pageParam, limit: PAGE }),
    ),
  getNextPageParam: (last) => (last.length === PAGE ? last[last.length - 1].id : undefined),
})
const entries = computed(() => data.value?.pages.flat() ?? [])
const options = [{ value: null as string | null, label: 'Semua data' }, ...ENTITY_OPTIONS]

function toggle(id: number) {
  const s = new Set(expanded.value)
  if (s.has(id)) s.delete(id)
  else s.add(id)
  expanded.value = s
}
const who = (e: AuditEntry) => e.user?.name ?? e.user?.email ?? 'Pengguna terhapus'
</script>

<template>
  <PageHeader title="Riwayat perubahan" subtitle="Siapa mengubah apa, dan kapan" back="/settings" />
  <div class="mb-4 max-w-xs">
    <AppSelect v-model="entity" :options="options" />
  </div>
  <div v-if="isPending" class="card h-48 animate-pulse" />
  <div v-else-if="!entries.length" class="card">
    <EmptyState :icon="History" title="Belum ada perubahan" />
  </div>
  <ul v-else class="card divide-y divide-line/70 overflow-hidden">
    <li v-for="e in entries" :key="e.id">
      <button
        type="button"
        class="flex w-full items-start gap-3 px-4 py-3 text-left"
        @click="toggle(e.id)"
      >
        <span
          class="mt-1.5 size-2 shrink-0 rounded-full"
          :class="{
            'bg-success': e.action === 'create',
            'bg-info': e.action === 'update',
            'bg-danger': e.action === 'delete',
          }"
        />
        <span class="min-w-0 flex-1">
          <span class="block text-sm">
            <strong>{{ who(e) }}</strong> {{ actionLabel(e.action) }}
            {{ entityInSentence(e.entity) }}
            <strong v-if="recordName(e.before, e.after)">{{
              recordName(e.before, e.after)
            }}</strong>
          </span>
          <span class="block text-xs text-muted">{{ formatDateTime(e.at) }}</span>
        </span>
        <ChevronDown
          class="mt-1 size-4 shrink-0 text-muted transition"
          :class="expanded.has(e.id) && 'rotate-180'"
        />
      </button>
      <dl
        v-if="expanded.has(e.id)"
        class="mx-4 mb-3 grid grid-cols-[auto_1fr] gap-x-4 gap-y-1 rounded-xl bg-bg p-3 text-xs"
      >
        <template v-for="c in changedFields(e.before, e.after)" :key="c.key">
          <dt class="font-semibold text-muted">{{ fieldLabel(c.key) }}</dt>
          <dd class="break-words">
            <template v-if="e.action === 'update'">
              <span class="text-danger line-through">{{ describeValue(c.before) }}</span> →
            </template>
            <span>{{ describeValue(e.action === 'delete' ? c.before : c.after) }}</span>
          </dd>
        </template>
      </dl>
    </li>
  </ul>
  <div v-if="hasNextPage" class="mt-4 flex justify-center">
    <AppButton variant="secondary" :loading="isFetchingNextPage" @click="fetchNextPage()"
      >Muat lagi</AppButton
    >
  </div>
</template>
