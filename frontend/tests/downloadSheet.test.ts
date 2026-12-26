import { mount } from '@vue/test-utils'
import { afterEach, describe, expect, it, vi } from 'vitest'
import { nextTick } from 'vue'
import DownloadSheet from '@/features/reports/DownloadSheet.vue'

afterEach(() => {
  vi.restoreAllMocks()
  vi.useRealTimers()
  document.body.innerHTML = ''
})

async function openAndClick(
  props: { report: string | null; query: string; printable?: boolean; printAll?: boolean },
  label: string,
) {
  const w = mount(DownloadSheet, { props, attachTo: document.body })
  await w.get('button').trigger('click')
  await nextTick()
  const btn = Array.from(document.body.querySelectorAll('button')).find((b) =>
    b.textContent?.includes(label),
  )!
  btn.click()
  await nextTick()
  return w
}

describe('DownloadSheet', () => {
  it('lets the reports home print every report itself', async () => {
    const print = vi.spyOn(window, 'print').mockImplementation(() => {})
    const w = await openAndClick({ report: null, query: '', printAll: true }, 'semua laporan')
    expect(w.emitted('print-all')).toHaveLength(1)
    expect(print).not.toHaveBeenCalled()
    w.unmount()
  })

  it('prints the current page on a report detail', async () => {
    vi.useFakeTimers()
    const print = vi.spyOn(window, 'print').mockImplementation(() => {})
    const w = await openAndClick({ report: 'vehicles', query: '', printable: true }, 'Cetak')
    vi.runAllTimers()
    expect(print).toHaveBeenCalledTimes(1)
    w.unmount()
  })
})
