export interface FieldChange {
  key: string
  before: unknown
  after: unknown
}

type Obj = Record<string, unknown> | null | undefined

const empty = (v: unknown) => v === null || v === undefined

/**
 * Fields that changed between two snapshots. For a created (`before` empty) or deleted
 * (`after` empty) record, every field that has a value is listed.
 */
export function changedFields(before: Obj, after: Obj): FieldChange[] {
  const keys = [...new Set([...Object.keys(before ?? {}), ...Object.keys(after ?? {})])]
  return keys
    .map((key) => ({ key, before: before?.[key], after: after?.[key] }))
    .filter((c) => {
      if (!before) return !empty(c.after)
      if (!after) return !empty(c.before)
      return JSON.stringify(c.before) !== JSON.stringify(c.after)
    })
}

const ENTITIES: Record<string, string> = {
  user: 'Pengguna',
  vehicle: 'Truk',
  maintenance: 'Maintenance',
  vehicle_tax: 'Pajak kendaraan',
  customer: 'Customer',
  order: 'DO',
  receipt: 'Penerimaan',
  receipt_photo: 'Foto surat jalan',
  payment: 'Pembayaran',
  expense: 'Pengeluaran',
  expense_category: 'Kategori pengeluaran',
  settings: 'Pengaturan usaha',
}

export const entityLabel = (e: string) => ENTITIES[e] ?? e

export const ENTITY_OPTIONS = Object.entries(ENTITIES).map(([value, label]) => ({ value, label }))

const ACTIONS = { create: 'menambah', update: 'mengubah', delete: 'menghapus' } as const
export const actionLabel = (a: string) => ACTIONS[a as keyof typeof ACTIONS] ?? a

/** Short human text for a snapshot value. */
export function describeValue(v: unknown): string {
  if (v === null || v === undefined || v === '') return '–'
  if (typeof v === 'boolean') return v ? 'Ya' : 'Tidak'
  if (typeof v === 'number') return v.toLocaleString('id-ID')
  if (typeof v === 'string') return v
  if (Array.isArray(v)) return `${v.length} item`
  if (typeof v === 'object') {
    const o = v as Record<string, unknown>
    for (const k of ['plate', 'name', 'number', 'email'])
      if (typeof o[k] === 'string') return o[k] as string
    return JSON.stringify(v)
  }
  return String(v)
}

/** A readable name for the record an audit entry is about. */
export function recordName(before: Obj, after: Obj): string {
  const o = after ?? before ?? {}
  for (const k of ['number', 'plate', 'name', 'email', 'description', 'businessName']) {
    if (typeof o[k] === 'string') return o[k] as string
  }
  return ''
}

const FIELDS: Record<string, string> = {
  id: 'ID',
  email: 'Email',
  name: 'Nama',
  plate: 'Plat',
  kind: 'Jenis',
  year: 'Tahun',
  notes: 'Catatan',
  active: 'Aktif',
  date: 'Tanggal',
  description: 'Keterangan',
  cost: 'Biaya',
  workshop: 'Bengkel',
  odometer: 'Odometer',
  dueDate: 'Jatuh tempo',
  paidDate: 'Tanggal bayar',
  phone: 'Telepon',
  address: 'Alamat',
  number: 'Nomor DO',
  vehicle: 'Truk',
  vehicleId: 'Truk',
  customer: 'Customer',
  origin: 'Asal',
  destination: 'Tujuan',
  items: 'Barang',
  price: 'Harga',
  departureCost: 'Modal berangkat',
  loadingFee: 'Jasa muat',
  unloadingFee: 'Jasa bongkar',
  profit: 'Laba',
  profitFinal: 'Laba final',
  paid: 'Dibayar',
  paymentStatus: 'Status bayar',
  status: 'Status',
  cancelReason: 'Alasan batal',
  hasShortage: 'Ada selisih',
  receiverName: 'Penerima',
  deliveryNoteNumber: 'No. surat jalan',
  photos: 'Foto',
  amount: 'Jumlah',
  method: 'Metode',
  doId: 'DO',
  receiptId: 'Penerimaan',
  contentType: 'Format',
  size: 'Ukuran',
  category: 'Kategori',
  businessName: 'Nama usaha',
}

export const fieldLabel = (k: string) => FIELDS[k] ?? k

/** Entity name inside a sentence: lower-case except acronyms ("DO"). */
export const entityInSentence = (e: string) => {
  const l = entityLabel(e)
  return l === l.toUpperCase() ? l : l.toLowerCase()
}
