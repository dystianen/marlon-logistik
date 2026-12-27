import { describe, expect, it } from 'vitest'
import {
  costChartData,
  PALETTES,
  percentChange,
  shortMonth,
  trendChartData,
} from '@/shared/lib/charts'

describe('percentChange', () => {
  it('compares with the previous month', () => {
    expect(percentChange(110, 100)).toBe(10)
    expect(percentChange(-800000, 9000000)).toBe(-109)
  })
  it('has no percentage when the previous month was zero or a loss', () => {
    expect(percentChange(50, 0)).toBeNull()
    expect(percentChange(50, -20)).toBeNull()
  })
})

describe('chart data', () => {
  it('names months in Indonesian', () => {
    expect(shortMonth('2026-01')).toBe('Jan')
    expect(shortMonth('2026-12')).toBe('Des')
  })
  it('colors a loss month red', () => {
    const d = trendChartData([
      { month: '2026-11', revenue: 9000000, netProfit: 9000000 },
      { month: '2026-12', revenue: 9000000, netProfit: -800000 },
    ])
    expect(d.labels).toEqual(['Nov', 'Des'])
    expect(d.datasets[0].label).toBe('Pendapatan')
    expect(d.datasets[1].label).toBe('Laba')
    const fill = d.datasets[1].backgroundColor as (ctx: unknown) => unknown
    expect(fill({ raw: 9000000, chart: {} })).toBe(PALETTES.dark.profit)
    expect(fill({ raw: -800000, chart: {} })).toBe(PALETTES.dark.loss)
  })
  it('drops empty cost slices and returns null when all are zero', () => {
    const d = costChartData({
      departure: 4000000,
      handling: 0,
      maintenance: 750000,
      taxes: 0,
      expenses: 0,
      trips: 120000,
    })
    expect(d?.labels).toEqual(['Modal berangkat', 'Maintenance', 'Uang jalan operasional'])
    expect(
      costChartData({ departure: 0, handling: 0, maintenance: 0, taxes: 0, expenses: 0, trips: 0 }),
    ).toBeNull()
  })
})

describe('chart palettes', () => {
  it('uses a separate, deeper palette in light mode', () => {
    const points = [{ month: '2026-12', revenue: 5, netProfit: 2 }]
    const dark = trendChartData(points, PALETTES.dark)
    const light = trendChartData(points, PALETTES.light)
    const swatch = (fill: unknown) => (fill as (ctx: unknown) => unknown)({ raw: 5, chart: {} })
    expect(swatch(dark.datasets[0].backgroundColor)).toBe(PALETTES.dark.revenue)
    expect(swatch(light.datasets[0].backgroundColor)).toBe(PALETTES.light.revenue)
    expect(PALETTES.light.revenue).not.toBe(PALETTES.dark.revenue)
  })
  it('gives every cost slice its own colour', () => {
    const all = { departure: 1, handling: 1, maintenance: 1, taxes: 1, expenses: 1, trips: 1 }
    const colors = costChartData(all, PALETTES.light)!.datasets[0].backgroundColor
    expect(new Set(colors).size).toBe(6)
  })
})

describe('chart options', () => {
  it('has no tooltip on the small donut (the legend lists every amount)', async () => {
    const { doughnutOptions, barOptionsFor } = await import('@/shared/lib/charts')
    expect(doughnutOptions.plugins?.tooltip?.enabled).toBe(false)
    expect(barOptionsFor().plugins?.tooltip?.displayColors).toBe(false)
  })
})
