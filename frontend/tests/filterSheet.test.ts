import { mount } from '@vue/test-utils'
import { afterEach, describe, expect, it } from 'vitest'
import { h, nextTick } from 'vue'
import FilterSheet from '@/shared/ui/FilterSheet.vue'

interface F {
  status: string | null
}

afterEach(() => {
  document.body.innerHTML = ''
})

function mountSheet(value: F) {
  return mount(FilterSheet<F>, {
    props: { open: true, value, defaults: { status: null } },
    slots: {
      default: ({ draft }: { draft: F }) =>
        h('button', { id: 'pick', onClick: () => (draft.status = 'lunas') }, 'pick'),
    },
    attachTo: document.body,
  })
}

const button = (text: string) =>
  Array.from(document.body.querySelectorAll('button')).find((b) => b.textContent?.trim() === text)!

describe('FilterSheet', () => {
  it('only applies the draft on Terapkan', async () => {
    const w = mountSheet({ status: null })
    ;(document.getElementById('pick') as HTMLButtonElement).click()
    await nextTick()
    expect(w.emitted('apply')).toBeUndefined()
    button('Terapkan').click()
    await nextTick()
    expect(w.emitted('apply')?.[0]).toEqual([{ status: 'lunas' }])
    w.unmount()
  })

  it('Reset applies the defaults', async () => {
    const w = mountSheet({ status: 'batal' })
    button('Reset').click()
    await nextTick()
    expect(w.emitted('apply')?.[0]).toEqual([{ status: null }])
    w.unmount()
  })

  it('closing without Terapkan applies nothing', async () => {
    const w = mountSheet({ status: null })
    ;(document.getElementById('pick') as HTMLButtonElement).click()
    await w.setProps({ open: false })
    expect(w.emitted('apply')).toBeUndefined()
    w.unmount()
  })
})
