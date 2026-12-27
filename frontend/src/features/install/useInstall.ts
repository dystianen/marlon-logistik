import { computed, ref } from 'vue'

/** Chrome/Edge's install event; not in the DOM typings yet. */
interface BeforeInstallPromptEvent extends Event {
  prompt(): Promise<void>
  userChoice: Promise<{ outcome: 'accepted' | 'dismissed' }>
}

const DISMISS_KEY = 'armada.installBannerDismissed'

const deferred = ref<BeforeInstallPromptEvent | null>(null)
const installed = ref(false)
const dismissed = ref(false)

const isIos = () =>
  /iphone|ipad|ipod/i.test(navigator.userAgent) ||
  (navigator.platform === 'MacIntel' && navigator.maxTouchPoints > 1)

const isStandalone = () =>
  window.matchMedia?.('(display-mode: standalone)').matches ||
  (navigator as Navigator & { standalone?: boolean }).standalone === true

/**
 * Call once before mounting: the browser fires `beforeinstallprompt` early,
 * often before any component exists.
 */
export function listenForInstall() {
  installed.value = isStandalone()
  try {
    dismissed.value = localStorage.getItem(DISMISS_KEY) === '1'
  } catch {
    dismissed.value = false
  }
  window.addEventListener('beforeinstallprompt', (e) => {
    // Show our own button instead of Chrome's mini-infobar.
    e.preventDefault()
    deferred.value = e as BeforeInstallPromptEvent
  })
  window.addEventListener('appinstalled', () => {
    installed.value = true
    deferred.value = null
  })
}

/** Install state for this device: one-tap prompt (Android/desktop) or iOS steps. */
export function useInstall() {
  const canPrompt = computed(() => !installed.value && deferred.value !== null)
  const ios = !installed.value && isIos()

  async function install() {
    const e = deferred.value
    if (!e) return
    deferred.value = null // the event can only be used once
    await e.prompt()
    const { outcome } = await e.userChoice
    if (outcome === 'accepted') installed.value = true
  }

  function dismissBanner() {
    dismissed.value = true
    try {
      localStorage.setItem(DISMISS_KEY, '1')
    } catch {
      // private mode: hidden for this visit only
    }
  }

  return { installed, canPrompt, ios, dismissed, install, dismissBanner }
}
