import { flushPromises, mount } from '@vue/test-utils'
import { afterEach, describe, expect, it, vi } from 'vitest'
import { defineComponent, h } from 'vue'
import { createMemoryHistory, createRouter } from 'vue-router'
import PageView from '@/layouts/PageView.vue'

afterEach(() => vi.restoreAllMocks())

// Pages in Armada have several root nodes (header, sheets, lists).
const multiRoot = (name: string) => defineComponent({ render: () => [h('h1', name), h('p', 'x')] })

describe('PageView', () => {
  it('animates multi-root pages without Vue transition warnings', async () => {
    const warn = vi.spyOn(console, 'warn').mockImplementation(() => {})
    const router = createRouter({
      history: createMemoryHistory(),
      routes: [
        { path: '/', component: multiRoot('A') },
        { path: '/b', component: multiRoot('B') },
      ],
    })
    await router.push('/')
    const w = mount(PageView, { global: { plugins: [router] } })
    await router.push('/b')
    await flushPromises()
    expect(w.find('.page-root').exists()).toBe(true)
    expect(warn.mock.calls.flat().join(' ')).not.toMatch(/non-element root node/)
  })
})
