export type DoStatus = 'dibuat' | 'berangkat' | 'diterima' | 'lunas' | 'batal'
export type PaymentStatus = 'belum' | 'sebagian' | 'lunas'
export type TaxKind = 'stnk_tahunan' | 'stnk_5_tahunan' | 'kir' | 'lainnya'
export type PaymentMethod = 'transfer' | 'tunai' | 'lainnya'
/** `deposit` is only set by the server, when a payment comes out of a customer deposit. */
export type PaymentSource = PaymentMethod | 'deposit'
export type VehicleCategory = 'lintas' | 'operasional'

export type UserRole = 'admin' | 'staf'

export interface User {
  id: number
  email: string
  name: string | null
  role: UserRole
}

/** Who added a record and when; staf may only change their own records for 24 hours. */
export interface Owned {
  createdBy?: number | null
  createdAt?: string
}

export interface AppConfig {
  devLogin: boolean
  businessName: string
}

export interface Vehicle extends Owned {
  id: number
  plate: string
  kind: string | null
  year: number | null
  notes: string | null
  active: boolean
  category: VehicleCategory
}

export interface Maintenance extends Owned {
  id: number
  vehicleId: number
  date: string
  description: string
  cost: number
  workshop: string | null
  odometer: number | null
  photos: { id: number; url: string }[]
}

export interface Tax extends Owned {
  id: number
  vehicleId: number
  kind: TaxKind
  dueDate: string
  paidDate: string | null
  cost: number
}

/** Uang jalan of an operational vehicle. */
export interface Trip extends Owned {
  id: number
  vehicleId: number
  date: string
  destination: string
  amount: number
  notes: string | null
}

export interface VehicleDetail extends Vehicle {
  maintenances: Maintenance[]
  taxes: Tax[]
  trips: Trip[]
}

export interface DueTax {
  id: number
  kind: TaxKind
  dueDate: string
  daysLeft: number
  vehicle: { id: number; plate: string }
}

export interface Customer extends Owned {
  id: number
  name: string
  phone: string | null
  address: string | null
  /** Deposits minus what was used to pay DOs. */
  depositBalance: number
}

export interface Deposit extends Owned {
  id: number
  customerId: number
  date: string
  amount: number
  method: PaymentMethod
  notes: string | null
}

export interface DepositUse {
  paymentId: number
  doId: number
  doNumber: string
  date: string
  amount: number
}

export interface DepositSummary {
  balance: number
  totalIn: number
  totalUsed: number
  deposits: Deposit[]
  uses: DepositUse[]
}

export interface OrderItem {
  id: number
  name: string
  qty: string
  unit: string
}

export interface OrderView extends Owned {
  id: number
  number: string
  date: string
  vehicle: { id: number; plate: string }
  customer: { id: number; name: string }
  origin: string | null
  destination: string | null
  items: OrderItem[]
  price: number
  departureCost: number
  loadingFee: number
  unloadingFee: number
  profit: number
  profitFinal: boolean
  paid: number
  paymentStatus: PaymentStatus
  status: DoStatus
  cancelReason: string | null
  notes: string | null
  hasShortage: boolean
}

export interface OrderInput {
  number?: string | null
  date: string
  vehicleId: number
  customerId?: number | null
  customerName?: string | null
  origin?: string | null
  destination?: string | null
  items: { name: string; qty: string; unit: string }[]
  price: number
  departureCost: number
  loadingFee: number
  notes?: string | null
}

export interface ReceiptItem {
  doItemId: number
  name: string
  unit: string
  qtySent: string
  qtyReceived: string
  shortage: string
}

export interface ReceiptView extends Owned {
  id: number
  doId: number
  date: string
  receiverName: string
  unloadingFee: number
  deliveryNoteNumber: string | null
  notes: string | null
  items: ReceiptItem[]
  photos: { id: number; url: string }[]
}

export interface ReceiptInput {
  date: string
  receiverName: string
  unloadingFee: number
  deliveryNoteNumber?: string | null
  notes?: string | null
  items: { doItemId: number; qtyReceived: string }[]
}

export interface Payment extends Owned {
  id: number
  doId: number
  date: string
  amount: number
  method: PaymentSource
  notes: string | null
}

export interface ReceivableOrder {
  orderId: number
  number: string
  receiptDate: string
  price: number
  paid: number
  outstanding: number
  ageDays: number
}

export interface Receivables {
  total: number
  customers: { customerId: number; name: string; total: number; orders: ReceivableOrder[] }[]
}

export interface ExpenseCategory {
  id: number
  name: string
}

export interface Expense extends Owned {
  id: number
  date: string
  category: { id: number; name: string }
  amount: number
  description: string | null
  vehicle: { id: number; plate: string } | null
}

export interface Period {
  from: string
  to: string
}

export interface ProfitLoss {
  period: Period
  revenue: number
  doCosts: { departure: number; loading: number; unloading: number; total: number }
  grossProfit: number
  maintenance: number
  taxes: number
  expenses: number
  /** Uang jalan of operational vehicles. */
  trips: number
  netProfit: number
  orderCount: number
  provisionalCount: number
}

export interface VehicleRow {
  vehicleId: number
  plate: string
  category: VehicleCategory
  orderCount: number
  revenue: number
  doCosts: number
  maintenance: number
  taxes: number
  expenses: number
  profit: number
}

export interface Spending {
  maintenance: {
    total: number
    items: {
      date: string
      plate: string
      description: string
      workshop: string | null
      cost: number
    }[]
  }
  taxes: {
    total: number
    items: { paidDate: string; plate: string; kind: TaxKind; dueDate: string; cost: number }[]
  }
  expenses: {
    total: number
    byCategory: {
      name: string
      total: number
      items: { date: string; description: string | null; plate: string | null; amount: number }[]
    }[]
  }
}

export interface BusinessSettings {
  businessName: string
  address: string | null
  phone: string | null
}

export interface AuditEntry {
  id: number
  at: string
  user: { id: number; email: string; name: string | null } | null
  entity: string
  entityId: number
  action: 'create' | 'update' | 'delete'
  before: Record<string, unknown> | null
  after: Record<string, unknown> | null
}

export interface Dashboard {
  monthProfit: number
  monthRevenue: number
  ordersOnRoad: number
  receivablesTotal: number
  receivablesCount: number
  taxesDue: DueTax[]
  recentOrders: OrderView[]
  prevMonthProfit: number
  trend: { month: string; revenue: number; netProfit: number }[]
  costBreakdown: {
    departure: number
    handling: number
    maintenance: number
    taxes: number
    expenses: number
    trips: number
  }
  vehicleProfit: { vehicleId: number; plate: string; category: VehicleCategory; profit: number }[]
}

/** This month's costs for the dashboard, for all vehicles or one category. */
export interface MonthCosts {
  category: VehicleCategory | null
  revenue: number
  profit: number
  costBreakdown: Dashboard['costBreakdown']
}

export interface MonthRow {
  month: string
  revenue: number
  doCosts: number
  maintenance: number
  taxes: number
  expenses: number
  netProfit: number
  orderCount: number
}

export interface Yearly {
  year: number
  months: MonthRow[]
  totals: MonthRow
  perVehicle: VehicleRow[]
}
