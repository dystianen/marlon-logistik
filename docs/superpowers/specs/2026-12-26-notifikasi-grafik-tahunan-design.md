# Desain — Notifikasi, Grafik Beranda, Laporan Tahunan, Tampilan "Bersih"

> Tambahan untuk Armada MVP (PRD v1.0). Tanggal: 26 Des 2026. Disetujui pemilik di percakapan.

## 1. Tujuan

- **Notifikasi:** pemilik dan admin langsung tahu hal yang perlu diurus (pajak, DO macet, piutang lama) dan aktivitas pengguna lain, tanpa harus membuka dan mengecek aplikasi.
- **Grafik beranda:** kondisi usaha terbaca sekilas.
- **Laporan tahunan:** rekap 12 bulan untuk evaluasi tahunan dan pajak usaha.
- **Tampilan:** lebih bersih dan tenang (gaya **C · Bersih**), jelas berbeda dari cash-tracker.

### Non-goals
- Pengingat service berbasis km dan pencatatan jarak rute. **Dibatalkan**: service tetap dicatat manual lewat form maintenance.
- Notifikasi lewat Telegram, WhatsApp, atau email.
- Ringkasan bulanan otomatis (tanggal 1). Masuk backlog.

### Anti-goals
- Notifikasi berulang untuk hal yang sama sampai diabaikan.
- Grafik yang angkanya berbeda dengan laporan.

## 2. Notifikasi

### 2.1 Saluran
- **Lonceng di aplikasi:** ikon lonceng di header (HP dan desktop) dengan titik merah berisi jumlah yang belum dibaca. Panel berisi daftar notifikasi terbaru. Mengetuk satu notifikasi menandainya sudah dibaca dan membuka halaman terkait. Ada tombol "Tandai semua dibaca".
- **Notifikasi HP (Web Push):** tombol **"Aktifkan notifikasi di perangkat ini"** di Pengaturan (dan sekali di panel lonceng kalau belum aktif). Berlaku per perangkat dan per browser. Di iPhone hanya jalan kalau Armada sudah di-install ke layar utama (iOS 16.4+), dan aplikasi menjelaskan ini. Push dikirim bersamaan dengan saat catatan notifikasi dibuat.

### 2.2 Jenis notifikasi
| Kode | Kapan | Untuk siapa | Kunci anti-duplikat |
|---|---|---|---|
| `tax_due` | Pajak belum dibayar dengan sisa hari = 30, 7, 0, atau < 0 (terlewat) | Semua pengguna | `tax:{id}:{d30|d7|d0|overdue}` |
| `order_stuck` | DO berstatus Berangkat, tanpa penerimaan, dan lebih dari **3 hari** sejak tanggal DO | Semua pengguna | `order_stuck:{do_id}` |
| `receivable_old` | Piutang (DO diterima, belum lunas) berumur ≥ 30 hari, lalu tiap kelipatan 30 hari | Semua pengguna | `receivable:{do_id}:{floor(umur/30)}` |
| `activity` | Pengguna membuat DO, mencatat penerimaan, atau mencatat pembayaran | Semua pengguna **kecuali** pelakunya | tanpa kunci (selalu baru) |
| `shortage` | Penerimaan disimpan dengan jumlah barang kurang dari yang dikirim | Semua pengguna kecuali pelakunya | `shortage:{receipt_id}` |

- Pengingat (`tax_due`, `order_stuck`, `receivable_old`) dibuat oleh **pemeriksaan terjadwal tiap jam**, dan sekali saat server start. Batas "pemeriksaan stage" memakai `<=`, jadi kalau server sempat mati, stage yang terlewat tetap dibuat satu kali, tanpa mengirim semua stage lama sekaligus: hanya stage paling akhir yang berlaku.
- Kabar (`activity`, `shortage`) dibuat langsung di transaksi yang sama dengan aksinya.
- Kunci anti-duplikat bersifat **per pengguna**: satu notifikasi per (pengguna, kunci).
- Contoh teks:
  - "Pajak KIR B 9101 XYZ jatuh tempo 7 hari lagi (5 Jan 2027)"
  - "DO-2612-004 sudah 4 hari berangkat, penerimaan belum dicatat"
  - "Piutang PT Maju Jaya DO-2612-001 sudah 30 hari: Rp 3.000.000"
  - "Pak Andi mencatat penerimaan DO-2612-001 (ada selisih barang)"
- Notifikasi lebih dari 90 hari dihapus otomatis.

### 2.3 Cara kerja (opsi A, dipilih)
Notifikasi **disimpan** di tabel, lengkap dengan status sudah/belum dibaca. Opsi B (dihitung langsung saat lonceng dibuka, push harian) tidak dipilih karena tidak ada tanda "sudah dibaca", lonceng akan terus menyala, dan push terlambat sampai besok paginya.

### 2.4 Teknis (keputusan builder)
- Tabel `notifications(id, user_id, kind, dedupe_key NULL, title, body, url, created_at, read_at)` dengan unique `(user_id, dedupe_key)` untuk kunci yang tidak NULL.
- Tabel `push_subscriptions(id, user_id, endpoint UNIQUE, p256dh, auth, user_agent, created_at)`. Langganan yang dijawab 404/410 oleh layanan push langsung dihapus.
- VAPID dari env `VAPID_PUBLIC_KEY`, `VAPID_PRIVATE_KEY`, `VAPID_SUBJECT`. Tanpa env ini, push dimatikan dan lonceng tetap jalan. Ada script pembuat kunci.
- Pengiriman push tidak menghambat request: dijalankan di task terpisah setelah commit, dan gagal kirim cukup dicatat di log.
- Service worker PWA diganti ke mode `injectManifest` dengan handler `push` dan `notificationclick` (membuka `url`).

## 3. Grafik beranda
Endpoint `/api/dashboard` ditambah:
- `prevMonthProfit`: untuk persentase naik/turun di kartu utama ("▲ 12% dari November"). Tidak ditampilkan kalau bulan lalu 0.
- `trend`: 6 bulan terakhir, berisi `{month, revenue, netProfit}`. Ditampilkan sebagai grafik batang pendapatan (teal muda) dan laba (teal tua).
- `costBreakdown` bulan ini: modal berangkat, jasa muat + bongkar, maintenance, pajak, pengeluaran. Ditampilkan sebagai donat dengan legenda dan nominal.
- `vehicleProfit` bulan ini: batang horizontal per truk, urut dari laba tertinggi, maksimal 5 truk.

Semua angka diambil dari fungsi laporan yang sama, jadi pasti cocok dengan halaman Laporan. Grafik memakai **Chart.js + vue-chartjs** (keputusan builder, sama seperti cash-tracker).

## 4. Laporan tahunan
- Tab baru **"Tahunan"** di Laporan, dengan pilihan tahun (default tahun ini).
- `GET /api/reports/yearly?year=2026` → `{year, months: [{month: "2026-01", revenue, doCosts, maintenance, taxes, expenses, netProfit, orderCount}] ×12, totals: {...}, perVehicle: [VehicleRow]}`. Setiap bulan memakai aturan PRD 3.9a yang sama.
- Isi tampilan: tabel 12 bulan plus baris total, grafik laba per bulan, dan tabel per truk setahun.
- Cetak/PDF dengan kop usaha. Excel: `report=yearly&year=2026` menghasilkan sheet **"Tahunan"** (12 bulan + total) dan **"Per Truk Tahunan"**. Ekspor `all` tetap berisi laporan per periode, tanpa tahunan.

## 5. Tampilan "Bersih" (gaya C)
- Latar `#F6F8F8`. Kartu putih solid, border `#E6EEED`, bayangan sangat halus. Teks utama `#14302F`.
- Hanya satu keluarga teal: `#0B4F4F`, `#11696A`, `#1A7F7F`, `#2A9A98`, `#7FC9C0`, `#C4E6E1`, `#DCEFEC`. Kuning, merah, dan hijau hanya untuk status.
- Kartu utama: gradasi radial teal (`#1F8A86 → #0B4F4F → #073838`) dengan lingkaran dekor halus.
- **Glass** (putih 72% + blur 16px + border putih) hanya di: menu bawah HP yang melayang (dengan jarak dari tepi dan sudut membulat), header atas yang menempel saat di-scroll, dan tombol lonceng.
- Berlaku di semua halaman yang sudah ada. Strukturnya tidak berubah, hanya token warna dan gaya kartu.

## 6. Yang diserahkan ke builder
- Teks persis notifikasi dan tata letak panel lonceng.
- Crate Web Push. Utamakan pure-Rust supaya image runtime tidak butuh OpenSSL.
- Warna grafik di dalam keluarga teal.
