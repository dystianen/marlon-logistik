import { CalendarRange, FileText, HandCoins, Receipt, Scale, Truck } from 'lucide-vue-next'
import type { Component } from 'vue'

export interface ReportDef {
  slug: 'laba-rugi' | 'per-truk' | 'daftar-do' | 'piutang' | 'pengeluaran' | 'tahunan'
  title: string
  /** Report name for `/api/reports/export.xlsx?report=`. */
  excel: 'profit-loss' | 'vehicles' | 'orders' | 'receivables' | 'spending' | 'yearly'
  icon: Component
  /** What the period control shows: a month/range, nothing (as of today), or a year. */
  period: 'range' | 'none' | 'year'
  printTitle: string
}

export const REPORTS: ReportDef[] = [
  {
    slug: 'laba-rugi',
    title: 'Laba Rugi',
    excel: 'profit-loss',
    icon: Scale,
    period: 'range',
    printTitle: 'Laporan Laba Rugi',
  },
  {
    slug: 'per-truk',
    title: 'Per Truk',
    excel: 'vehicles',
    icon: Truck,
    period: 'range',
    printTitle: 'Laporan per Truk',
  },
  {
    slug: 'daftar-do',
    title: 'Daftar DO',
    excel: 'orders',
    icon: FileText,
    period: 'range',
    printTitle: 'Daftar DO',
  },
  {
    slug: 'piutang',
    title: 'Piutang',
    excel: 'receivables',
    icon: HandCoins,
    period: 'none',
    printTitle: 'Laporan Piutang',
  },
  {
    slug: 'pengeluaran',
    title: 'Pengeluaran',
    excel: 'spending',
    icon: Receipt,
    period: 'range',
    printTitle: 'Laporan Pengeluaran',
  },
  {
    slug: 'tahunan',
    title: 'Tahunan',
    excel: 'yearly',
    icon: CalendarRange,
    period: 'year',
    printTitle: 'Laporan Tahunan',
  },
]

export const reportBySlug = (slug: string) => REPORTS.find((r) => r.slug === slug)

/** Route guard for `/reports/:type`: unknown types go back to the reports home. */
export function reportGuard(to: {
  params: Record<string, unknown>
  query: Record<string, unknown>
}): true | { path: string; query: Record<string, unknown> } {
  return reportBySlug(String(to.params.type)) ? true : { path: '/reports', query: to.query }
}
