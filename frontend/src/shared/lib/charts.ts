import {
  ArcElement,
  BarElement,
  CategoryScale,
  Chart,
  type ChartOptions,
  type ScriptableContext,
  Legend,
  LinearScale,
  Tooltip,
  type TooltipItem,
} from 'chart.js'
import { computed } from 'vue'
import { formatRupiah, formatRupiahShort } from './rupiah'
import { useTheme } from './theme'

Chart.register(BarElement, ArcElement, CategoryScale, LinearScale, Tooltip, Legend)
Chart.defaults.font.family = "'Poppins', ui-sans-serif, system-ui, sans-serif"

export type ChartTheme = 'dark' | 'light'

export interface ChartPalette {
  /** Revenue and profit bars fade from the base colour (bottom) to the end colour (top). */
  revenue: string
  revenueEnd: string
  profit: string
  profitEnd: string
  loss: string
  /** Cost slices and per-truck bars, in order. */
  series: string[]
  text: string
  grid: string
}

/**
 * Bright, distinct hues. Dark mode gets light pastel-bright tones that glow on
 * the graphite glass; light mode gets deeper tones that hold up on white.
 */
export const PALETTES: Record<ChartTheme, ChartPalette> = {
  dark: {
    revenue: '#7C6CFF',
    revenueEnd: '#C59BFF',
    profit: '#FF9A3D',
    profitEnd: '#FFD66B',
    loss: '#FF6B6B',
    series: ['#60B4FF', '#FFC44D', '#B28DFF', '#5EE49A', '#FF8CC6', '#FF9F5A'],
    text: '#C3B8AD',
    grid: 'rgb(255 255 255 / 0.08)',
  },
  light: {
    revenue: '#5B45E0',
    revenueEnd: '#A46BF5',
    profit: '#EC6A1F',
    profitEnd: '#F5B52E',
    loss: '#E5484D',
    series: ['#2F80ED', '#E59A0B', '#7B5CE6', '#1F9D57', '#D9468F', '#EA6A26'],
    text: '#6B6159',
    grid: 'rgb(60 45 30 / 0.1)',
  },
}

/** Chart colours for the theme on screen right now. */
export function useChartPalette() {
  const { theme } = useTheme()
  return computed(() => PALETTES[theme.value])
}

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

/**
 * Vertical gradient fill for a bar. Before the chart is laid out (and for the
 * legend swatch) there is no chart area yet, so the base colour is used.
 */
export function gradientFill(from: string, to: string) {
  return (ctx: ScriptableContext<'bar'>): string | CanvasGradient => {
    const area = ctx.chart?.chartArea
    if (!area) return from
    const g = ctx.chart.ctx.createLinearGradient(0, area.bottom, 0, area.top)
    g.addColorStop(0, from)
    g.addColorStop(1, to)
    return g
  }
}

export function trendChartData(points: MonthPoint[], p: ChartPalette = PALETTES.dark) {
  const profitFill = gradientFill(p.profit, p.profitEnd)
  return {
    labels: points.map((m) => shortMonth(m.month)),
    datasets: [
      {
        label: 'Pendapatan',
        data: points.map((m) => m.revenue),
        backgroundColor: gradientFill(p.revenue, p.revenueEnd),
        borderRadius: 8,
        maxBarThickness: 28,
      },
      {
        label: 'Laba',
        data: points.map((m) => m.netProfit),
        backgroundColor: (ctx: ScriptableContext<'bar'>) =>
          Number(ctx.raw) < 0 ? p.loss : profitFill(ctx),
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

export function costChartData(b: CostBreakdown, p: ChartPalette = PALETTES.dark) {
  const slices = [
    ['Modal berangkat', b.departure],
    ['Jasa muat & bongkar', b.handling],
    ['Maintenance', b.maintenance],
    ['Pajak', b.taxes],
    ['Pengeluaran', b.expenses],
    ['Uang jalan operasional', b.trips],
  ] as const
  const kept = slices.map((s, i) => [s[0], s[1], p.series[i]!] as const).filter(([, v]) => v > 0)
  if (!kept.length) return null
  return {
    labels: kept.map(([l]) => l),
    datasets: [
      { data: kept.map(([, v]) => v), backgroundColor: kept.map(([, , c]) => c), borderWidth: 0 },
    ],
  }
}

const tooltipBase = { backgroundColor: '#2A2420', padding: 10, cornerRadius: 10 }

/** Bar chart options; tick and grid colours follow the theme. */
export function barOptionsFor(p: ChartPalette = PALETTES.dark): ChartOptions<'bar'> {
  return {
    responsive: true,
    maintainAspectRatio: false,
    color: p.text,
    plugins: {
      legend: {
        position: 'bottom',
        labels: { boxWidth: 10, boxHeight: 10, usePointStyle: true, color: p.text },
      },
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
      x: { grid: { display: false }, border: { display: false }, ticks: { color: p.text } },
      y: {
        border: { display: false },
        grid: { color: p.grid },
        ticks: {
          color: p.text,
          callback: (v) => formatRupiahShort(Number(v)).replace('Rp ', ''),
          maxTicksLimit: 5,
        },
      },
    },
  }
}

export const doughnutOptions: ChartOptions<'doughnut'> = {
  responsive: true,
  maintainAspectRatio: false,
  cutout: '68%',
  // The canvas is small and the legend beside it already lists every amount,
  // so a tooltip would only be clipped and cover the total in the middle.
  plugins: { legend: { display: false }, tooltip: { enabled: false } },
}
