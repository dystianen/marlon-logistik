/** Checks done before sending a DO; returns the first problem or `null`. */
export function validateOrderForm(f: {
  vehicleId: number | null
  customerName: string
  price: number | null
}): string | null {
  if (f.vehicleId === null) return 'Pilih truk dulu'
  if (!f.customerName.trim()) return 'Isi nama customer'
  // An untouched price field must not silently become Rp 0 (the DO would show Lunas at once).
  if (f.price === null) return 'Isi harga ke customer'
  return null
}
