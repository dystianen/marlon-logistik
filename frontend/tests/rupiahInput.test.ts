import { mount } from '@vue/test-utils'
import { describe, expect, it } from 'vitest'
import RupiahInput from '@/shared/ui/RupiahInput.vue'

describe('RupiahInput', () => {
  it('shows dots while typing and emits the number', async () => {
    const wrapper = mount(RupiahInput, { props: { modelValue: null, label: 'Harga' } })
    const input = wrapper.get('input')
    await input.setValue('1500000')
    expect((input.element as HTMLInputElement).value).toBe('1.500.000')
    expect(wrapper.emitted('update:modelValue')?.at(-1)).toEqual([1500000])
  })

  it('accepts a pasted dotted amount', async () => {
    const wrapper = mount(RupiahInput, { props: { modelValue: null } })
    await wrapper.get('input').setValue('Rp 2.750.000')
    expect(wrapper.emitted('update:modelValue')?.at(-1)).toEqual([2750000])
  })

  it('emits null when cleared', async () => {
    const wrapper = mount(RupiahInput, { props: { modelValue: 5000 } })
    expect((wrapper.get('input').element as HTMLInputElement).value).toBe('5.000')
    await wrapper.get('input').setValue('')
    expect(wrapper.emitted('update:modelValue')?.at(-1)).toEqual([null])
  })

  it('follows an outside change of the model', async () => {
    const wrapper = mount(RupiahInput, { props: { modelValue: 1000 } })
    await wrapper.setProps({ modelValue: 250000 })
    expect((wrapper.get('input').element as HTMLInputElement).value).toBe('250.000')
  })
})

describe('RupiahInput paste with decimals', () => {
  it('drops the decimal part after a comma', async () => {
    const wrapper = mount(RupiahInput, { props: { modelValue: null } })
    await wrapper.get('input').setValue('1.500.000,00')
    expect(wrapper.emitted('update:modelValue')?.at(-1)).toEqual([1500000])
    expect((wrapper.get('input').element as HTMLInputElement).value).toBe('1.500.000')
  })
})
