import {
  ChartColumn,
  FileText,
  HandCoins,
  History,
  House,
  Menu,
  Receipt,
  Settings,
  Truck,
  Users,
} from 'lucide-vue-next'
import type { Component } from 'vue'

export interface NavItem {
  to: string
  label: string
  icon: Component
}

/** Desktop sidebar. */
export const SIDEBAR: NavItem[] = [
  { to: '/', label: 'Beranda', icon: House },
  { to: '/orders', label: 'DO', icon: FileText },
  { to: '/vehicles', label: 'Kendaraan', icon: Truck },
  { to: '/receivables', label: 'Piutang', icon: HandCoins },
  { to: '/expenses', label: 'Pengeluaran', icon: Receipt },
  { to: '/customers', label: 'Customer', icon: Users },
  { to: '/reports', label: 'Laporan', icon: ChartColumn },
  { to: '/history', label: 'Riwayat', icon: History },
  { to: '/settings', label: 'Pengaturan', icon: Settings },
]

/** Phone bottom bar; the rest lives under "Lainnya". */
export const BOTTOM: NavItem[] = [
  { to: '/', label: 'Beranda', icon: House },
  { to: '/orders', label: 'DO', icon: FileText },
  { to: '/vehicles', label: 'Kendaraan', icon: Truck },
  { to: '/reports', label: 'Laporan', icon: ChartColumn },
  { to: '/more', label: 'Lainnya', icon: Menu },
]

/** Pages reached from "Lainnya" on phones. */
export const MORE: NavItem[] = SIDEBAR.filter((i) => !BOTTOM.some((b) => b.to === i.to))

/** Whether `path` belongs to nav item `to`. */
export function isActive(to: string, path: string): boolean {
  if (to === '/') return path === '/'
  if (to === '/more') return MORE.some((m) => path.startsWith(m.to)) || path === '/more'
  return path === to || path.startsWith(`${to}/`)
}
