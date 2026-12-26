import {
  ArcElement,
  BarElement,
  CategoryScale,
  Chart,
  type ChartOptions,
  Legend,
  LinearScale,
  Tooltip,
  type TooltipItem,
} from 'chart.js'
import { formatRupiah, formatRupiahShort } from './rupiah'

Chart.register(BarElement, ArcElement, CategoryScale, LinearScale, Tooltip, Legend)
Chart.defaults.font.family = "'Plus Jakarta Sans', ui-sans-serif, system-ui, sans-serif"
Chart.defaults.color = '#6B807E'

/** The teal family, darkest first (spec §5). */
export const TEAL = ['#0B4F4F', '#11696A', '#1A7F7F', '#2A9A98', '#7FC9C0', '#C4E6E1', '#DCEFEC']
const LOSS = '#C8423B'
const MONTHS = ['Jan', 'Feb', 'Mar', 'Apr', 'Mei', 'Jun', 'Jul', 'Agu', 'Sep', 'Okt', 'Nov', 'Des']

/** `"2026-12"` → `"Des"`. */
export const shortMonth = (month: string) => MONTHS[Number(month.slice(5, 7)) - 1]

/** Whole percent change; `null` when the previous value is zero or negative. */
export function percentChange(cur: number, prev: number): number | null {
  if (prev <= 0) return null
  return Math.round(((cur - prev) / prev) * 100)
}

export interface MonthPoint {
  month: string
  revenue: number
  netProfit: number
}

export function trendChartData(points: MonthPoint[]) {
  return {
    labels: points.map((p) => shortMonth(p.month)),
    datasets: [
      {
        label: 'Pendapatan',
        data: points.map((p) => p.revenue),
        backgroundColor: '#DCEFEC',
        borderRadius: 8,
        maxBarThickness: 28,
      },
      {
        label: 'Laba',
        data: points.map((p) => p.netProfit),
        backgroundColor: points.map((p) => (p.netProfit < 0 ? LOSS : '#11696A')),
        borderRadius: 8,
        maxBarThickness: 28,
      },
    ],
  }
}

export interface CostBreakdown {
  departure: number
  handling: number
  maintenance: number
  taxes: number
  expenses: number
}

export function costChartData(b: CostBreakdown) {
  const slices = [
    ['Modal berangkat', b.departure],
    ['Jasa muat & bongkar', b.handling],
    ['Maintenance', b.maintenance],
    ['Pajak', b.taxes],
    ['Pengeluaran', b.expenses],
  ] as const
  const colors = [TEAL[0], TEAL[2], TEAL[3], TEAL[4], TEAL[5]]
  const kept = slices.map((s, i) => [s[0], s[1], colors[i]] as const).filter(([, v]) => v > 0)
  if (!kept.length) return null
  return {
    labels: kept.map(([l]) => l),
    datasets: [
      { data: kept.map(([, v]) => v), backgroundColor: kept.map(([, , c]) => c), borderWidth: 0 },
    ],
  }
}

const tooltipBase = { backgroundColor: '#14302F', padding: 10, cornerRadius: 10 }

export const barOptions: ChartOptions<'bar'> = {
  responsive: true,
  maintainAspectRatio: false,
  plugins: {
    legend: { position: 'bottom', labels: { boxWidth: 10, boxHeight: 10, usePointStyle: true } },
    tooltip: {
      ...tooltipBase,
      displayColors: false,
      callbacks: {
        label: (ctx: TooltipItem<'bar'>) =>
          `${ctx.dataset.label}: ${formatRupiah(ctx.parsed.y ?? 0)}`,
      },
    },
  },
  scales: {
    x: { grid: { display: false }, border: { display: false } },
    y: {
      border: { display: false },
      grid: { color: '#EEF3F2' },
      ticks: { callback: (v) => formatRupiahShort(Number(v)).replace('Rp ', ''), maxTicksLimit: 5 },
    },
  },
}

export const doughnutOptions: ChartOptions<'doughnut'> = {
  responsive: true,
  maintainAspectRatio: false,
  cutout: '68%',
  // The canvas is small and the legend beside it already lists every amount,
  // so a tooltip would only be clipped and cover the total in the middle.
  plugins: { legend: { display: false }, tooltip: { enabled: false } },
}
