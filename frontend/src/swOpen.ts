/** The parts of `Clients` / `WindowClient` used when a notification is tapped. */
interface WindowLike {
  focus(): Promise<unknown>
  navigate(url: string): Promise<unknown>
}
interface ClientsLike {
  matchAll(opts: { type: 'window'; includeUncontrolled: boolean }): Promise<readonly WindowLike[]>
  openWindow(url: string): Promise<unknown>
}

/**
 * Shows `url`: reuses an open Armada window when it can be navigated, otherwise
 * opens a new one. `navigate` rejects for windows this worker doesn't control
 * (first load after install), so that case falls back to `openWindow`.
 */
export async function openTarget(clients: ClientsLike, url: string): Promise<void> {
  const [win] = await clients.matchAll({ type: 'window', includeUncontrolled: true })
  if (win) {
    try {
      await win.focus()
      await win.navigate(url)
      return
    } catch {
      // fall through
    }
  }
  await clients.openWindow(url)
}
