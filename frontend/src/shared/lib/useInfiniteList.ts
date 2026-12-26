import { keepPreviousData, useInfiniteQuery } from '@tanstack/vue-query'
import { computed } from 'vue'

export interface Page<T> {
  items: T[]
  nextCursor: string | null
}

/**
 * Cursor-paged list: `fetchPage(null)` loads the first page, then each page's
 * `nextCursor` loads the next one. `pages` exposes the raw pages (for summaries).
 */
export function useInfiniteList<T, P extends Page<T>>(
  key: () => unknown[],
  fetchPage: (cursor: string | null) => Promise<P>,
) {
  const q = useInfiniteQuery({
    queryKey: computed(key),
    initialPageParam: null as string | null,
    queryFn: ({ pageParam }) => fetchPage(pageParam),
    getNextPageParam: (last: P) => last.nextCursor ?? undefined,
    // Keep showing the current list while a new filter loads (no skeleton flash).
    placeholderData: keepPreviousData,
  })
  const items = computed(() => q.data.value?.pages.flatMap((p) => p.items) ?? [])
  const firstPage = computed(() => q.data.value?.pages[0])
  return { ...q, items, firstPage }
}
