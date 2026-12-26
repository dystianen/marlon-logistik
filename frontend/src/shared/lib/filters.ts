import type { DoStatus } from '@/shared/api/types'
import { monthRange } from './date'

/** Query values as vue-router gives them. */
type RawQuery = Record<string, unknown>

const STATUSES: DoStatus[] = ['dibuat', 'berangkat', 'diterima', 'lunas', 'batal']
const MONTH = /^\d{4}-(0[1-9]|1[0-2])$/
const DAY = /^\d{4}-\d{2}-\d{2}$/

const str = (v: unknown): string | null => (typeof v === 'string' && v !== '' ? v : null)
const posInt = (v: unknown): number | null => {
  const s = str(v)
  if (!s || !/^\d+$/.test(s)) return null
  const n = Number(s)
  return n > 0 ? n : null
}

/** Period shared by every list: a month, a date range, or all time. */
export interface PeriodState {
  month: string | null
  from: string | null
  to: string | null
}

function parsePeriod(q: RawQuery, defaultMonth: string): PeriodState {
  if (q.period === 'all') return { month: null, from: null, to: null }
  const from = str(q.from)
  const to = str(q.to)
  if (from && to && DAY.test(from) && DAY.test(to)) return { month: null, from, to }
  const month = str(q.month)
  return { month: month && MONTH.test(month) ? month : defaultMonth, from: null, to: null }
}

function periodQuery(p: PeriodState, defaultMonth: string): Record<string, string> {
  if (p.month) return p.month === defaultMonth ? {} : { month: p.month }
  if (p.from && p.to) return { from: p.from, to: p.to }
  return { period: 'all' }
}

function periodParams(p: PeriodState): { from: string | null; to: string | null } {
  if (p.month) return monthRange(p.month)
  return { from: p.from, to: p.to }
}

export interface OrderFilterState extends PeriodState {
  q: string
  status: DoStatus | null
  vehicleId: number | null
  customerId: number | null
  shortage: boolean
}

export function parseOrderQuery(q: RawQuery, defaultMonth: string): OrderFilterState {
  const status = str(q.status)
  return {
    ...parsePeriod(q, defaultMonth),
    q: str(q.q) ?? '',
    status: STATUSES.includes(status as DoStatus) ? (status as DoStatus) : null,
    vehicleId: posInt(q.vehicle),
    customerId: posInt(q.customer),
    shortage: q.shortage === '1',
  }
}

/** URL query for `s`; defaults are left out so a clean list has a clean URL. */
export function orderQuery(s: OrderFilterState, defaultMonth: string): Record<string, string> {
  const out: Record<string, string> = {}
  if (s.status) out.status = s.status
  if (s.vehicleId) out.vehicle = String(s.vehicleId)
  if (s.customerId) out.customer = String(s.customerId)
  if (s.shortage) out.shortage = '1'
  Object.assign(out, periodQuery(s, defaultMonth))
  if (s.q.trim()) out.q = s.q.trim()
  return out
}

/** Parameters for `GET /orders/page`. */
export function orderApiParams(s: OrderFilterState) {
  return {
    ...periodParams(s),
    status: s.status,
    vehicleId: s.vehicleId,
    customerId: s.customerId,
    shortage: s.shortage ? true : null,
    q: s.q.trim() || null,
  }
}

export type OrderFilterKey = 'status' | 'vehicleId' | 'customerId' | 'shortage'

/** Filters shown as removable chips (the period has its own control). */
export function activeOrderFilters(s: OrderFilterState): { key: OrderFilterKey }[] {
  const out: { key: OrderFilterKey }[] = []
  if (s.status) out.push({ key: 'status' })
  if (s.vehicleId) out.push({ key: 'vehicleId' })
  if (s.customerId) out.push({ key: 'customerId' })
  if (s.shortage) out.push({ key: 'shortage' })
  return out
}

export interface ExpenseFilterState extends PeriodState {
  categoryId: number | null
  vehicleId: number | null
}

export function parseExpenseQuery(q: RawQuery, defaultMonth: string): ExpenseFilterState {
  return {
    ...parsePeriod(q, defaultMonth),
    categoryId: posInt(q.category),
    vehicleId: posInt(q.vehicle),
  }
}

export function expenseQuery(s: ExpenseFilterState, defaultMonth: string): Record<string, string> {
  const out: Record<string, string> = {}
  if (s.categoryId) out.category = String(s.categoryId)
  if (s.vehicleId) out.vehicle = String(s.vehicleId)
  return { ...out, ...periodQuery(s, defaultMonth) }
}

export function expenseApiParams(s: ExpenseFilterState) {
  return { categoryId: s.categoryId, vehicleId: s.vehicleId, ...periodParams(s) }
}

export type ExpenseFilterKey = 'categoryId' | 'vehicleId'

export function activeExpenseFilters(s: ExpenseFilterState): { key: ExpenseFilterKey }[] {
  const out: { key: ExpenseFilterKey }[] = []
  if (s.categoryId) out.push({ key: 'categoryId' })
  if (s.vehicleId) out.push({ key: 'vehicleId' })
  return out
}

/** Report period: a month (default the current one) or a date range; no "all time". */
export function parseReportPeriod(q: RawQuery, defaultMonth: string): PeriodState {
  const p = parsePeriod(q, defaultMonth)
  return p.month || (p.from && p.to) ? p : { month: defaultMonth, from: null, to: null }
}

export function reportPeriodQuery(p: PeriodState, defaultMonth: string): Record<string, string> {
  return periodQuery(p, defaultMonth)
}
