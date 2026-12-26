import { mount } from '@vue/test-utils'
import { afterEach, describe, expect, it, vi } from 'vitest'
import InfiniteSentinel from '@/shared/ui/InfiniteSentinel.vue'

let fire: (visible: boolean) => void = () => {}
class FakeObserver {
  constructor(cb: (e: { isIntersecting: boolean }[]) => void) {
    fire = (v) => cb([{ isIntersecting: v }])
  }
  observe() {}
  disconnect() {}
}

afterEach(() => vi.unstubAllGlobals())

describe('InfiniteSentinel', () => {
  it('asks again when a page finished loading and it is still in view', async () => {
    vi.stubGlobal('IntersectionObserver', FakeObserver)
    const w = mount(InfiniteSentinel, { props: { loading: false, done: false } })
    fire(true)
    expect(w.emitted('visible')).toHaveLength(1)
    await w.setProps({ loading: true })
    await w.setProps({ loading: false })
    expect(w.emitted('visible')).toHaveLength(2)
  })
  it('stays quiet once everything is loaded or when out of view', async () => {
    vi.stubGlobal('IntersectionObserver', FakeObserver)
    const w = mount(InfiniteSentinel, { props: { loading: false, done: false } })
    fire(false)
    await w.setProps({ loading: true })
    await w.setProps({ loading: false })
    expect(w.emitted('visible')).toBeUndefined()
  })
})
