import { describe, expect, it, vi } from 'vitest'
import { openTarget } from '@/swOpen'

describe('openTarget (notification click)', () => {
  it('navigates an open window to the target', async () => {
    const win = { focus: vi.fn(async () => win), navigate: vi.fn(async () => win) }
    const clients = { matchAll: vi.fn(async () => [win]), openWindow: vi.fn() }
    await openTarget(clients, '/orders/1')
    expect(win.navigate).toHaveBeenCalledWith('/orders/1')
    expect(clients.openWindow).not.toHaveBeenCalled()
  })

  it('opens a new window when navigating the open one fails', async () => {
    const win = {
      focus: vi.fn(async () => win),
      navigate: vi.fn(async () => {
        throw new TypeError('not controlled')
      }),
    }
    const clients = { matchAll: vi.fn(async () => [win]), openWindow: vi.fn(async () => null) }
    await openTarget(clients, '/orders/1')
    expect(clients.openWindow).toHaveBeenCalledWith('/orders/1')
  })

  it('opens a window when none is open', async () => {
    const clients = { matchAll: vi.fn(async () => []), openWindow: vi.fn(async () => null) }
    await openTarget(clients, '/vehicles/2')
    expect(clients.openWindow).toHaveBeenCalledWith('/vehicles/2')
  })
})
