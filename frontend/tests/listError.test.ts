import { mount } from '@vue/test-utils'
import { describe, expect, it } from 'vitest'
import { ApiError } from '@/shared/api/client'
import ListError from '@/shared/ui/ListError.vue'

describe('ListError', () => {
  it('shows the server message and offers a retry', async () => {
    const w = mount(ListError, {
      props: { error: new ApiError(400, 'validation', 'Parameter tidak valid') },
    })
    expect(w.text()).toContain('Gagal memuat data')
    expect(w.text()).toContain('Parameter tidak valid')
    await w.get('button').trigger('click')
    expect(w.emitted('retry')).toHaveLength(1)
  })
  it('explains a network problem', () => {
    const w = mount(ListError, {
      props: { error: new ApiError(0, 'network', 'Tidak ada koneksi internet. Coba lagi.') },
    })
    expect(w.text()).toContain('Tidak ada koneksi internet')
  })
})
