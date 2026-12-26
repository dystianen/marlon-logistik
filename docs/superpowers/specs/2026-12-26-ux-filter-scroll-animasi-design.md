# Desain (singkat) — Filter, Infinite Scroll, Animasi, Font Poppins

> Disetujui pemilik di percakapan, 26 Des 2026.

**Tujuan:** daftar DO dan pengeluaran nyaman dipakai di HP walaupun datanya ratusan baris, filter jelas dan tidak hilang, dan perpindahan layar terasa halus seperti cash-tracker.

**Non-goals:** mengubah struktur halaman lain. Infinite scroll hanya untuk DO dan Pengeluaran (Riwayat sudah punya paging).

## Keputusan
1. **Filter:** satu baris berisi kolom cari + tombol **Filter** dengan angka jumlah filter aktif. Tombol membuka bottom sheet:
   - **DO:** periode (bulan / rentang / semua waktu), status, truk, customer, ada selisih.
   - **Pengeluaran:** periode, kategori, truk.

   Ada tombol **Terapkan** dan **Reset**. Filter aktif tampil sebagai chip yang bisa dihapus (✕). Filter disimpan di **query URL**, jadi kembali dari detail tidak menghapus filter.
2. **Infinite scroll:** halaman 30 baris dengan keyset cursor `(date desc, id desc)`. Halaman berikutnya dimuat otomatis saat sentinel di bawah terlihat, dengan indikator "Memuat…". Ringkasan (jumlah DO dan laba, total pengeluaran) dihitung server untuk **seluruh** hasil filter.
   - `GET /api/orders/page?{filter}&limit=&cursor=` → `{items, nextCursor, summary:{count, profit}}`. `profit` = jumlah laba DO non-batal. `/api/orders` (array) tetap ada untuk pemakai lain.
   - `GET /api/expenses?…&limit=&cursor=` → `{items, total, count, nextCursor}` (tanpa `limit` perilakunya sama seperti sekarang).
3. **Animasi** (meniru cash-tracker):
   - Token `--ease-out: cubic-bezier(.22,1,.36,1)`, `--ease-spring: cubic-bezier(.34,1.56,.64,1)`, durasi 160/240/360 ms, halaman 280 ms.
   - Transisi halaman: fade + naik 10 px (`out-in`).
   - Utility `reveal`/`stagger` untuk kartu dan baris (jeda 40 ms, maksimal 6).
   - Modal dan bottom sheet meluncur dengan spring, backdrop fade.
   - Tombol `active:scale-[.97]`. Penanda menu bawah meluncur ke item aktif. Skeleton shimmer saat memuat.
   - Semua dimatikan saat `prefers-reduced-motion`.
4. **Font:** Poppins 400/500/600/700 (`@fontsource/poppins`) menggantikan Plus Jakarta Sans. Angka tetap `tabular-nums`.

## Pendekatan
Paging keyset dipilih, bukan offset. Offset bisa melompat atau mengulang baris kalau ada DO baru masuk saat sedang di-scroll, dan makin lambat di halaman belakang.
