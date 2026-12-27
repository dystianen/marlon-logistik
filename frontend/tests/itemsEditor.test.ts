import { mount } from '@vue/test-utils'
import { describe, expect, it } from 'vitest'
import ItemsEditor from '@/features/orders/ItemsEditor.vue'

type Row = { key: number; name: string; qty: string; unit: string }

async function addRow(start: Row[]) {
  const wrapper = mount(ItemsEditor, { props: { modelValue: start } })
  const add = wrapper.findAll('button').find((b) => b.text().includes('Tambah barang'))!
  await add.trigger('click')
  return (wrapper.emitted('update:modelValue')!.at(-1)![0] as Row[]).at(-1)!
}

describe('ItemsEditor units', () => {
  it('defaults a new first item to ton', async () => {
    expect((await addRow([])).unit).toBe('ton')
  })
  it('copies the unit of the row above', async () => {
    expect((await addRow([{ key: 1, name: 'Semen', qty: '10', unit: 'kubik' }])).unit).toBe('kubik')
  })
  it('lists ton, kg, kubik and more in a dropdown', () => {
    const wrapper = mount(ItemsEditor, {
      props: { modelValue: [{ key: 1, name: '', qty: '', unit: 'ton' }] },
    })
    const units = wrapper.findAll('select option').map((o) => o.attributes('value'))
    expect(units).toEqual(expect.arrayContaining(['ton', 'kg', 'kubik', 'sak', 'unit']))
    expect(wrapper.get('select').element.value).toBe('ton')
  })
  it('lets a unit outside the list be typed under "Lainnya"', async () => {
    const row = { key: 1, name: 'Oli', qty: '4', unit: 'ton' }
    const wrapper = mount(ItemsEditor, { props: { modelValue: [row] } })
    expect(wrapper.find('input[placeholder^="Tulis satuan"]').exists()).toBe(false)
    await wrapper.get('select').setValue('__other')
    expect(row.unit).toBe('')
    const other = wrapper.get('input[placeholder^="Tulis satuan"]')
    await other.setValue('drum')
    expect(row.unit).toBe('drum')
    expect(wrapper.get('select').element.value).toBe('__other')
  })
  it('shows a saved unit that is not in the list as typed text', () => {
    const wrapper = mount(ItemsEditor, {
      props: { modelValue: [{ key: 1, name: 'Oli', qty: '4', unit: 'drum' }] },
    })
    expect(wrapper.get('select').element.value).toBe('__other')
    expect(
      (wrapper.get('input[placeholder^="Tulis satuan"]').element as HTMLInputElement).value,
    ).toBe('drum')
  })
})
