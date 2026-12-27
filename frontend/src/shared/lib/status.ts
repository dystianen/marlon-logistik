import type { DoStatus, PaymentStatus, TaxKind } from '@/shared/api/types'

export type Tone = 'neutral' | 'info' | 'primary' | 'success' | 'warning' | 'danger'

const STATUS: Record<DoStatus, [string, Tone]> = {
  dibuat: ['Dibuat', 'neutral'],
  berangkat: ['Berangkat', 'info'],
  diterima: ['Diterima', 'primary'],
  lunas: ['Lunas', 'success'],
  batal: ['Batal', 'danger'],
}

export const statusLabel = (s: DoStatus) => STATUS[s][0]
export const statusTone = (s: DoStatus): Tone => STATUS[s][1]

export const DO_STEPS: DoStatus[] = ['dibuat', 'berangkat', 'diterima', 'lunas']

const PAYMENT: Record<PaymentStatus, [string, Tone]> = {
  belum: ['Belum bayar', 'warning'],
  sebagian: ['Sebagian', 'info'],
  lunas: ['Lunas', 'success'],
}

export const paymentLabel = (s: PaymentStatus) => PAYMENT[s][0]
export const paymentTone = (s: PaymentStatus): Tone => PAYMENT[s][1]

export const TAX_KINDS: { value: TaxKind; label: string }[] = [
  { value: 'stnk_tahunan', label: 'STNK tahunan' },
  { value: 'stnk_5_tahunan', label: 'STNK 5 tahunan' },
  { value: 'kir', label: 'KIR' },
  { value: 'lainnya', label: 'Lainnya' },
]

export const taxKindLabel = (k: TaxKind) => TAX_KINDS.find((t) => t.value === k)?.label ?? k

export const PAYMENT_METHODS = [
  { value: 'transfer', label: 'Transfer' },
  { value: 'tunai', label: 'Tunai' },
  { value: 'lainnya', label: 'Lainnya' },
] as const

export const methodLabel = (m: string) =>
  m === 'deposit' ? 'Deposit' : (PAYMENT_METHODS.find((p) => p.value === m)?.label ?? m)

export const VEHICLE_CATEGORIES = [
  { value: 'lintas', label: 'Lintas' },
  { value: 'operasional', label: 'Operasional' },
] as const
