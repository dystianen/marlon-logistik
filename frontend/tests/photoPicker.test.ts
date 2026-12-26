import { flushPromises, mount } from '@vue/test-utils'
import { afterEach, describe, expect, it, vi } from 'vitest'

const compress = vi.fn(async () => new Blob(['jpg'], { type: 'image/jpeg' }))
vi.mock('@/shared/lib/compressImage', () => ({ compressImage: compress }))

afterEach(() => {
  vi.unstubAllGlobals()
  compress.mockClear()
})

describe('PhotoPicker', () => {
  it('compresses a HEIC photo and uploads it as JPEG', async () => {
    const fetchMock = vi.fn(async () => new Response(JSON.stringify({ id: 9 }), { status: 201 }))
    vi.stubGlobal('fetch', fetchMock)
    const { default: PhotoPicker } = await import('@/features/orders/PhotoPicker.vue')
    const wrapper = mount(PhotoPicker, { props: { orderId: 7, photos: [] } })
    const input = wrapper.get('input[type=file]')
    const file = new File(['raw'], 'IMG_1.HEIC', { type: 'image/heic' })
    Object.defineProperty(input.element, 'files', { value: [file] })
    await input.trigger('change')
    await flushPromises()
    expect(compress).toHaveBeenCalledWith(file)
    expect(fetchMock).toHaveBeenCalledTimes(1)
    const [url, init] = fetchMock.mock.calls[0] as unknown as [string, RequestInit]
    expect(url).toBe('/api/orders/7/receipt/photos')
    expect((init.headers as Record<string, string>)['Content-Type']).toBe('image/jpeg')
    expect(wrapper.emitted('changed')).toBeTruthy()
  })

  it('shows the server message when an upload fails', async () => {
    vi.stubGlobal(
      'fetch',
      vi.fn(
        async () =>
          new Response(
            JSON.stringify({ error: 'payload_too_large', message: 'Ukuran foto maksimal 10 MB' }),
            {
              status: 413,
            },
          ),
      ),
    )
    const { default: PhotoPicker } = await import('@/features/orders/PhotoPicker.vue')
    const wrapper = mount(PhotoPicker, { props: { orderId: 7, photos: [] } })
    const input = wrapper.get('input[type=file]')
    Object.defineProperty(input.element, 'files', {
      value: [new File(['x'], 'a.jpg', { type: 'image/jpeg' })],
    })
    await input.trigger('change')
    await flushPromises()
    expect(wrapper.text()).toContain('Ukuran foto maksimal 10 MB')
  })
})
