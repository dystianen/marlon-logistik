import { ref } from 'vue'
import { api, ApiError } from '@/shared/api/client'

/** VAPID keys arrive as base64url; `PushManager.subscribe` wants raw bytes. */
export function urlBase64ToUint8Array(s: string): Uint8Array<ArrayBuffer> {
  const padded = (s + '='.repeat((4 - (s.length % 4)) % 4)).replace(/-/g, '+').replace(/_/g, '/')
  const raw = atob(padded)
  const out = new Uint8Array(new ArrayBuffer(raw.length))
  for (let i = 0; i < raw.length; i++) out[i] = raw.charCodeAt(i)
  return out
}

const isIos = () => /iphone|ipad|ipod/i.test(navigator.userAgent)
const isStandalone = () =>
  window.matchMedia?.('(display-mode: standalone)').matches ||
  (navigator as Navigator & { standalone?: boolean }).standalone === true

/**
 * Web Push opt-in for this device: checks support, asks permission, subscribes
 * and registers the subscription with the server.
 */
export function usePush() {
  const supported = ref(false)
  const needsInstall = ref(false)
  const enabled = ref(false)
  const busy = ref(false)
  const error = ref<string | null>(null)
  let publicKey: string | null = null

  const browserCan = () =>
    'serviceWorker' in navigator && 'PushManager' in window && 'Notification' in window

  async function init() {
    if (!browserCan()) {
      needsInstall.value = isIos() && !isStandalone()
      return
    }
    try {
      publicKey = (await api<{ publicKey: string | null }>('GET', '/push/key')).publicKey
    } catch {
      publicKey = null
    }
    supported.value = publicKey !== null
    if (!supported.value) return
    const reg = await navigator.serviceWorker.ready
    enabled.value =
      Notification.permission === 'granted' && (await reg.pushManager.getSubscription()) !== null
  }

  async function enable() {
    if (!publicKey) return
    busy.value = true
    error.value = null
    try {
      const permission = await Notification.requestPermission()
      if (permission !== 'granted') {
        error.value = 'Izin notifikasi ditolak. Aktifkan lewat pengaturan browser.'
        return
      }
      const reg = await navigator.serviceWorker.ready
      const sub = await reg.pushManager.subscribe({
        userVisibleOnly: true,
        applicationServerKey: urlBase64ToUint8Array(publicKey),
      })
      const json = sub.toJSON()
      await api('POST', '/push/subscriptions', {
        endpoint: json.endpoint,
        keys: json.keys,
        userAgent: navigator.userAgent,
      })
      enabled.value = true
    } catch (e) {
      error.value =
        e instanceof ApiError ? e.message : 'Gagal mengaktifkan notifikasi di perangkat ini'
    } finally {
      busy.value = false
    }
  }

  async function disable() {
    busy.value = true
    error.value = null
    try {
      const reg = await navigator.serviceWorker.ready
      const sub = await reg.pushManager.getSubscription()
      if (sub) {
        await api('POST', '/push/unsubscribe', { endpoint: sub.endpoint })
        await sub.unsubscribe()
      }
      enabled.value = false
    } catch (e) {
      error.value = e instanceof ApiError ? e.message : 'Gagal mematikan notifikasi'
    } finally {
      busy.value = false
    }
  }

  void init()
  return { supported, needsInstall, enabled, busy, error, enable, disable }
}
