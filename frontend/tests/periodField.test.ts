import { mount } from '@vue/test-utils'
import { describe, expect, it } from 'vitest'
import PeriodField from '@/shared/ui/PeriodField.vue'

const tab = (w: ReturnType<typeof mount>, text: string) =>
  w.findAll('button').find((b) => b.text() === text)!

describe('PeriodField', () => {
  it('switches to a date range with both dates prefilled', async () => {
    const w = mount(PeriodField, {
      props: { modelValue: { month: '2026-12', from: null, to: null } },
    })
    await tab(w, 'Rentang').trigger('click')
    const v = w.emitted('update:modelValue')!.at(-1)![0] as {
      month: null
      from: string
      to: string
    }
    expect(v.month).toBeNull()
    expect(v.from).toMatch(/^\d{4}-\d{2}-01$/)
    expect(v.to).toMatch(/^\d{4}-\d{2}-\d{2}$/)
    await w.setProps({ modelValue: v })
    expect(w.findAll('input[type=date]')).toHaveLength(2)
  })
  it('shows the range inputs for a range model', () => {
    const w = mount(PeriodField, {
      props: { modelValue: { month: null, from: '2026-12-01', to: '2026-12-15' } },
    })
    expect(w.findAll('input[type=date]')).toHaveLength(2)
  })
})
