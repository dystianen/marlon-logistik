import { VueQueryPlugin, QueryClient } from '@tanstack/vue-query'
import { flushPromises, mount } from '@vue/test-utils'
import { afterEach, describe, expect, it, vi } from 'vitest'

const push = vi.fn()
vi.mock('vue-router', () => ({ useRouter: () => ({ push }) }))

const page = (unread: number) => ({
  unread,
  items: [
    {
      id: 5,
      userId: 1,
      kind: 'activity',
      title: 'DO baru DO-2612-001',
      body: 'Andi membuat DO',
      url: '/orders/1',
      createdAt: new Date().toISOString(),
      readAt: null,
    },
  ],
})

afterEach(() => {
  vi.unstubAllGlobals()
  push.mockClear()
  document.body.innerHTML = ''
})

async function mountBell(unread: number) {
  const calls: [string, RequestInit | undefined][] = []
  vi.stubGlobal(
    'fetch',
    vi.fn(async (url: string, init?: RequestInit) => {
      calls.push([url, init])
      if (url.startsWith('/api/notifications/5/read')) return new Response(null, { status: 204 })
      if (url.startsWith('/api/push/key')) return Response.json({ publicKey: null })
      return Response.json(page(unread))
    }),
  )
  const { default: NotificationBell } =
    await import('@/features/notifications/NotificationBell.vue')
  const qc = new QueryClient()
  const wrapper = mount(NotificationBell, {
    global: { plugins: [[VueQueryPlugin, { queryClient: qc }]] },
    attachTo: document.body,
  })
  await flushPromises()
  return { wrapper, calls }
}

describe('NotificationBell', () => {
  it('caps the badge at 9+', async () => {
    const { wrapper } = await mountBell(12)
    expect(wrapper.get('[data-test="badge"]').text()).toBe('9+')
    wrapper.unmount()
  })

  it('marks an item read and opens its page', async () => {
    const { wrapper, calls } = await mountBell(1)
    await wrapper.get('button[aria-label="Notifikasi"]').trigger('click')
    await flushPromises()
    const item = Array.from(document.body.querySelectorAll('button')).find((b) =>
      b.textContent?.includes('DO baru DO-2612-001'),
    )
    expect(item).toBeTruthy()
    item!.click()
    await flushPromises()
    expect(calls.some(([u, i]) => u === '/api/notifications/5/read' && i?.method === 'POST')).toBe(
      true,
    )
    expect(push).toHaveBeenCalledWith('/orders/1')
    wrapper.unmount()
  })
})
