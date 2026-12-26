import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { flushPromises, mount } from '@vue/test-utils'
import { afterEach, describe, expect, it, vi } from 'vitest'
import { defineComponent, h } from 'vue'
import { useBusinessName } from '@/shared/api/useAppConfig'

afterEach(() => vi.unstubAllGlobals())

function mountWith() {
  const Probe = defineComponent({
    setup() {
      const name = useBusinessName()
      return () => h('span', name.value)
    },
  })
  return mount(Probe, {
    global: { plugins: [[VueQueryPlugin, { queryClient: new QueryClient() }]] },
  })
}

describe('useBusinessName', () => {
  it('uses the business name from the server', async () => {
    vi.stubGlobal(
      'fetch',
      vi.fn(async () => Response.json({ businessName: 'CV Marlon Logistik', devLogin: true })),
    )
    const w = mountWith()
    await flushPromises()
    expect(w.text()).toBe('CV Marlon Logistik')
  })
  it('falls back to Armada while loading or on error', async () => {
    vi.stubGlobal(
      'fetch',
      vi.fn(async () => new Response('x', { status: 500 })),
    )
    const w = mountWith()
    expect(w.text()).toBe('Armada')
    await flushPromises()
    expect(w.text()).toBe('Armada')
  })
})
