import { flushPromises, mount } from '@vue/test-utils'
import { afterEach, describe, expect, it, vi } from 'vitest'

const compress = vi.fn(async () => new Blob(['jpg'], { type: 'image/jpeg' }))
vi.mock('@/shared/lib/compressImage', () => ({ compressImage: compress }))

const paths = {
  uploadPath: '/orders/7/receipt/photos',
  deletePath: (id: number) => `/photos/${id}`,
}

afterEach(() => {
  vi.unstubAllGlobals()
  compress.mockClear()
})

describe('PhotoPicker', () => {
  it('compresses a HEIC photo and uploads it as JPEG', async () => {
    const fetchMock = vi.fn(async () => new Response(JSON.stringify({ id: 9 }), { status: 201 }))
    vi.stubGlobal('fetch', fetchMock)
    const { default: PhotoPicker } = await import('@/shared/ui/PhotoPicker.vue')
    const wrapper = mount(PhotoPicker, { props: { ...paths, photos: [] } })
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
    const { default: PhotoPicker } = await import('@/shared/ui/PhotoPicker.vue')
    const wrapper = mount(PhotoPicker, { props: { ...paths, photos: [] } })
    const input = wrapper.get('input[type=file]')
    Object.defineProperty(input.element, 'files', {
      value: [new File(['x'], 'a.jpg', { type: 'image/jpeg' })],
    })
    await input.trigger('change')
    await flushPromises()
    expect(wrapper.text()).toContain('Ukuran foto maksimal 10 MB')
  })
})

describe('PhotoPicker sources', () => {
  it('offers the camera and the gallery', async () => {
    const { default: PhotoPicker } = await import('@/shared/ui/PhotoPicker.vue')
    const wrapper = mount(PhotoPicker, { props: { ...paths, photos: [] } })
    const inputs = wrapper.findAll('input[type=file]')
    expect(inputs).toHaveLength(2)
    expect(inputs[0]!.attributes('capture')).toBe('environment')
    expect(inputs[1]!.attributes('capture')).toBeUndefined()
    expect(wrapper.text()).toContain('Kamera')
    expect(wrapper.text()).toContain('Galeri')
  })
})

describe('PhotoPicker delete', () => {
  it('asks before deleting a photo', async () => {
    const fetchMock = vi.fn(async () => new Response(null, { status: 204 }))
    vi.stubGlobal('fetch', fetchMock)
    const { default: PhotoPicker } = await import('@/shared/ui/PhotoPicker.vue')
    const wrapper = mount(PhotoPicker, {
      props: { ...paths, photos: [{ id: 3, url: '/api/photos/3' }] },
      attachTo: document.body,
    })
    await wrapper.get('button[aria-label="Hapus foto"]').trigger('click')
    await flushPromises()
    expect(fetchMock).not.toHaveBeenCalled()
    const confirm = Array.from(document.body.querySelectorAll('button')).find(
      (b) => b.textContent?.trim() === 'Hapus foto',
    )
    expect(confirm).toBeTruthy()
    confirm!.click()
    await flushPromises()
    expect(fetchMock).toHaveBeenCalledTimes(1)
    const [url, init] = fetchMock.mock.calls[0] as unknown as [string, RequestInit]
    expect(url).toBe('/api/photos/3')
    expect(init.method).toBe('DELETE')
    wrapper.unmount()
  })
})
