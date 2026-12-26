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
  it('defaults a new first item to box', async () => {
    expect((await addRow([])).unit).toBe('box')
  })
  it('copies the unit of the row above', async () => {
    expect((await addRow([{ key: 1, name: 'Semen', qty: '10', unit: 'kubik' }])).unit).toBe('kubik')
  })
  it('suggests box, kg, tonase and kubik', () => {
    const wrapper = mount(ItemsEditor, { props: { modelValue: [] } })
    const units = wrapper.findAll('datalist option').map((o) => o.attributes('value'))
    expect(units).toEqual(expect.arrayContaining(['box', 'kg', 'tonase', 'kubik']))
  })
})
