# Desain (singkat) — Halaman Laporan: beranda + detail

> Disetujui pemilik: opsi A (26 Des 2026). Contoh tampilan: `.superpowers/brainstorm/…/laporan.html`.

**Masalah:** enam tab tergeser ke samping dan terpotong, periode memakai dua kontrol bertumpuk, tabel lebar tidak terbaca di HP, tombol unduh hanya ikon, dan ringkasan laba ada di paling bawah.

**Desain:**
- **`/reports` (beranda laporan):**
  - Judul + tombol **Unduh** (sheet: Excel semua laporan, Cetak/PDF ringkasan).
  - Tombol periode (pill → FilterSheet dengan PeriodField: Bulan/Rentang; tanpa "Semua").
  - Kartu hero: laba bersih + Pendapatan, Biaya (= pendapatan − laba bersih), Margin (laba/pendapatan; "–" kalau pendapatan 0).
  - 6 kartu laporan dengan angka kunci:
    | Laporan | Angka kunci |
    |---|---|
    | Laba Rugi | margin |
    | Per Truk | jumlah truk aktif di periode |
    | Daftar DO | jumlah DO |
    | Piutang | total sekarang |
    | Pengeluaran | total periode |
    | Tahunan | tahun dari periode |
- **`/reports/:type`** (`laba-rugi`, `per-truk`, `daftar-do`, `piutang`, `pengeluaran`, `tahunan`):
  - Tombol kembali + judul + **Unduh** (sheet: Cetak / PDF, Excel laporan ini).
  - Periode (Piutang: "per hari ini", tanpa periode; Tahunan: pemilih tahun ‹ 2026 ›).
  - Isi laporan: **kartu di HP, tabel di desktop (≥768px)**.
    - Per Truk: kartu dengan bar laba dan rincian bisa dibuka.
    - Daftar DO: kartu seperti halaman DO.
    - Tahunan: 12 kartu bulan dengan bar laba.
  - Tipe tidak dikenal → kembali ke `/reports`.
- Periode disimpan di query URL (`month` / `from`+`to`; default bulan ini) dan dibawa saat pindah beranda ↔ detail. Tahunan memakai `year`.
- Kop cetak tetap (PrintHeader). Saat cetak, tampilan memakai versi tabel.

**Keputusan builder:** "Biaya" di hero = pendapatan − laba bersih, supaya angkanya pasti cocok dengan Laba Rugi. Ikon kartu memakai lucide.
