import { flushPromises } from '@vue/test-utils'
import { afterEach, describe, expect, it, vi } from 'vitest'
import { urlBase64ToUint8Array, usePush } from '@/features/notifications/usePush'

afterEach(() => {
  vi.unstubAllGlobals()
})

function stubBrowser(permission: NotificationPermission) {
  const posted: unknown[] = []
  vi.stubGlobal(
    'fetch',
    vi.fn(async (url: string, init?: RequestInit) => {
      if (url === '/api/push/key') return Response.json({ publicKey: 'AQID' })
      if (url === '/api/push/subscriptions') {
        posted.push(JSON.parse(String(init?.body)))
        return new Response(null, { status: 201 })
      }
      return new Response(null, { status: 404 })
    }),
  )
  vi.stubGlobal('Notification', {
    permission: 'default',
    requestPermission: vi.fn(async () => permission),
  })
  vi.stubGlobal('PushManager', function PushManager() {})
  const subscribe = vi.fn(async () => ({
    toJSON: () => ({ endpoint: 'https://p/1', keys: { p256dh: 'x', auth: 'y' } }),
  }))
  Object.defineProperty(navigator, 'serviceWorker', {
    configurable: true,
    value: {
      ready: Promise.resolve({ pushManager: { subscribe, getSubscription: async () => null } }),
    },
  })
  return { posted, subscribe }
}

describe('urlBase64ToUint8Array', () => {
  it('decodes base64url', () => {
    expect(Array.from(urlBase64ToUint8Array('AQID'))).toEqual([1, 2, 3])
  })
})

describe('usePush', () => {
  it('subscribes and registers the device', async () => {
    const { posted, subscribe } = stubBrowser('granted')
    const push = usePush()
    await flushPromises()
    expect(push.supported.value).toBe(true)
    await push.enable()
    expect(subscribe).toHaveBeenCalledWith(expect.objectContaining({ userVisibleOnly: true }))
    expect(posted).toEqual([
      { endpoint: 'https://p/1', keys: { p256dh: 'x', auth: 'y' }, userAgent: navigator.userAgent },
    ])
    expect(push.enabled.value).toBe(true)
  })

  it('explains a denied permission', async () => {
    const { posted } = stubBrowser('denied')
    const push = usePush()
    await flushPromises()
    await push.enable()
    expect(push.error.value).toBe('Izin notifikasi ditolak. Aktifkan lewat pengaturan browser.')
    expect(posted).toEqual([])
    expect(push.enabled.value).toBe(false)
  })
})
