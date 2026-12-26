import { afterEach, describe, expect, it, vi } from 'vitest'
import { compressImage } from '@/shared/lib/compressImage'

afterEach(() => {
  vi.unstubAllGlobals()
  vi.restoreAllMocks()
})

function stubCanvas() {
  const drawImage = vi.fn()
  const toBlob = vi.fn((cb: (b: Blob | null) => void, type: string) =>
    cb(new Blob(['x'], { type })),
  )
  const canvas = { width: 0, height: 0, getContext: () => ({ drawImage }), toBlob }
  const real = document.createElement.bind(document)
  vi.spyOn(document, 'createElement').mockImplementation((tag: string) =>
    tag === 'canvas' ? (canvas as unknown as HTMLCanvasElement) : real(tag),
  )
  return { canvas, drawImage, toBlob }
}

describe('compressImage', () => {
  it('scales the longest side down to 1600 and exports JPEG', async () => {
    const close = vi.fn()
    vi.stubGlobal(
      'createImageBitmap',
      vi.fn(async () => ({ width: 4000, height: 3000, close })),
    )
    const { canvas, drawImage, toBlob } = stubCanvas()
    const blob = await compressImage(new File(['a'], 'a.heic', { type: 'image/heic' }))
    expect(canvas.width).toBe(1600)
    expect(canvas.height).toBe(1200)
    expect(drawImage).toHaveBeenCalledWith(expect.anything(), 0, 0, 1600, 1200)
    expect(toBlob).toHaveBeenCalledWith(expect.any(Function), 'image/jpeg', 0.82)
    expect(blob.type).toBe('image/jpeg')
    expect(close).toHaveBeenCalled()
  })

  it('keeps small images at their size', async () => {
    vi.stubGlobal(
      'createImageBitmap',
      vi.fn(async () => ({ width: 800, height: 600, close() {} })),
    )
    const { canvas } = stubCanvas()
    await compressImage(new File(['a'], 'a.jpg', { type: 'image/jpeg' }))
    expect([canvas.width, canvas.height]).toEqual([800, 600])
  })

  it('explains when the photo cannot be read', async () => {
    vi.stubGlobal(
      'createImageBitmap',
      vi.fn(async () => Promise.reject(new Error('decode'))),
    )
    await expect(compressImage(new File(['a'], 'a.heic'))).rejects.toThrow(
      'Foto tidak bisa dibaca. Coba ambil ulang dengan kamera.',
    )
  })
})
