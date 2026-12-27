import { ref, watch } from 'vue'

/** Look of the app: a fixed theme, or follow the phone/computer setting. */
export type ThemeMode = 'dark' | 'light' | 'system'
export type Theme = 'dark' | 'light'

export const THEME_KEY = 'armada:theme'
/** Browser bar colour per theme (matches --color-canvas). */
const BAR: Record<Theme, string> = { dark: '#1b1714', light: '#f4f1ec' }

function readMode(): ThemeMode {
  try {
    const v = localStorage.getItem(THEME_KEY)
    return v === 'light' || v === 'system' ? v : 'dark'
  } catch {
    return 'dark'
  }
}

const media = () =>
  typeof window !== 'undefined' && typeof window.matchMedia === 'function'
    ? window.matchMedia('(prefers-color-scheme: light)')
    : null

export function resolveTheme(mode: ThemeMode, prefersLight = media()?.matches ?? false): Theme {
  if (mode === 'system') return prefersLight ? 'light' : 'dark'
  return mode
}

const mode = ref<ThemeMode>(readMode())
const theme = ref<Theme>(resolveTheme(mode.value))

function apply() {
  theme.value = resolveTheme(mode.value)
  const root = document.documentElement
  root.dataset.theme = theme.value
  document.querySelector('meta[name="theme-color"]')?.setAttribute('content', BAR[theme.value])
}

let started = false
/** Applies the saved theme and follows system changes; call once at startup. */
export function startTheme() {
  if (started) return
  started = true
  apply()
  media()?.addEventListener?.('change', () => {
    if (mode.value === 'system') apply()
  })
  watch(mode, (m) => {
    try {
      localStorage.setItem(THEME_KEY, m)
    } catch {
      // Storage disabled: the choice lasts for this visit.
    }
    apply()
  })
}

export function useTheme() {
  return {
    mode,
    theme,
    setMode: (m: ThemeMode) => (mode.value = m),
    /** Dark ⇄ light (leaves "system" for a fixed choice). */
    toggle: () => (mode.value = theme.value === 'dark' ? 'light' : 'dark'),
  }
}
