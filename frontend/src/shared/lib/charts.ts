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
Chart.defaults.font.family = "'Poppins', ui-sans-serif, system-ui, sans-serif"
// Neutral greys that read on both the dark and the light theme.
Chart.defaults.color = '#9A938C'

/** Teal family tuned to read on the dark glass, strongest first. */
export const TEAL = ['#2AB5A8', '#178078', '#8FE0D3', '#5FD0C2', '#C7F3EC', '#1F5F5B', '#E3FAF6']
const LOSS = '#FF7D74'
const PROFIT = '#2AB5A8'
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
        backgroundColor: 'rgb(150 140 130 / 0.35)',
        borderRadius: 8,
        maxBarThickness: 28,
      },
      {
        label: 'Laba',
        data: points.map((p) => p.netProfit),
        backgroundColor: points.map((p) => (p.netProfit < 0 ? LOSS : PROFIT)),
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
  /** Uang jalan of operational vehicles. */
  trips: number
}

export function costChartData(b: CostBreakdown) {
  const slices = [
    ['Modal berangkat', b.departure],
    ['Jasa muat & bongkar', b.handling],
    ['Maintenance', b.maintenance],
    ['Pajak', b.taxes],
    ['Pengeluaran', b.expenses],
    ['Uang jalan operasional', b.trips],
  ] as const
  const colors = [TEAL[0], TEAL[2], TEAL[1], TEAL[4], TEAL[3], '#F4B84F']
  const kept = slices.map((s, i) => [s[0], s[1], colors[i]] as const).filter(([, v]) => v > 0)
  if (!kept.length) return null
  return {
    labels: kept.map(([l]) => l),
    datasets: [
      { data: kept.map(([, v]) => v), backgroundColor: kept.map(([, , c]) => c), borderWidth: 0 },
    ],
  }
}

const tooltipBase = { backgroundColor: '#2A2420', padding: 10, cornerRadius: 10 }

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
      grid: { color: 'rgb(150 140 130 / 0.16)' },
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
