import { describe, expect, it } from 'vitest'
import { costChartData, percentChange, shortMonth, trendChartData } from '@/shared/lib/charts'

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
    expect(d.datasets[1].backgroundColor).toEqual(['#2AB5A8', '#FF7D74'])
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

describe('chart options', () => {
  it('has no tooltip on the small donut (the legend lists every amount)', async () => {
    const { doughnutOptions, barOptions } = await import('@/shared/lib/charts')
    expect(doughnutOptions.plugins?.tooltip?.enabled).toBe(false)
    expect(barOptions.plugins?.tooltip?.displayColors).toBe(false)
  })
})
