# Armada — konteks proyek

Aplikasi pembukuan untuk **satu usaha angkutan truk**. Isinya armada, maintenance, pajak kendaraan, DO, penerimaan, pembayaran customer, pengeluaran bulanan, dan laporan yang bisa dicetak. Spesifikasi lengkap ada di [PRD.md](PRD.md). Baca PRD sebelum mengubah perilaku apa pun.

## Pengguna
- Hanya **pemilik dan admin**, dengan akses yang **sama persis**. Tidak ada peran atau persetujuan. Sopir tidak memakai aplikasi.
- Pemilik mengisi dari **HP**, admin mengecek dari **desktop**. Setiap layar harus enak dipakai di keduanya.
- Semua perubahan data wajib masuk `audit_log`.

## Istilah domain
| Istilah | Arti |
|---|---|
| DO | Delivery Order: satu perjalanan angkut untuk satu customer |
| Harga | Ongkos angkut yang ditagih ke customer |
| Modal berangkat | Uang yang dikeluarkan saat truk berangkat (uang jalan, solar) |
| Jasa muat / jasa bongkar | Upah orang untuk memuat / membongkar barang. **Selalu biaya**, bukan pemasukan |
| Penerimaan | Barang sampai di customer. **Satu per DO**, berisi nama penerima, qty diterima, jasa bongkar, serta nomor dan foto surat jalan |
| Surat jalan | Dokumen dari **sistem lain**. Di sini hanya nomor dan foto yang sudah ditandatangani |
| Laba DO | Harga − modal berangkat − jasa muat − jasa bongkar |

Status DO: `dibuat → berangkat → diterima → lunas`, ditambah `batal`. Status `diterima` dan `lunas` diturunkan dari data penerimaan dan pembayaran, bukan diisi manual.

## Stack (mengikuti `~/Dev/cash-tracker`)
- **Backend** (`backend/`): Rust, axum 0.8, sqlx 0.8 (Postgres 16), migrasi otomatis saat start, REST `/api/*`, cookie session, login email + password (Argon2id, `backend/src/password.rs`).
- **Frontend** (`frontend/`): Vue 3 + Vite + TypeScript, @tanstack/vue-query, pinia, vue-router, lucide-vue-next. PWA.
- **Produksi**: Podman compose (`db`, `backend`, `web` = Caddy + SPA statis). Foto surat jalan di bucket **Cloudflare R2** private (S3 API, `backend/src/storage.rs`), dengan fallback folder lokal `UPLOAD_DIR` untuk dev dan test.
- Saat butuh pola (auth, error, config, layout, komponen UI), **lihat cash-tracker dan salin seperlunya**. Jangan ikut menyalin fitur yang tidak relevan: Telegram, grup, enkripsi, parser, i18n, dan login Google.

## Aturan
- Uang selalu integer Rupiah (`BIGINT` / `number`), tanpa float.
- Teks UI dalam Bahasa Indonesia, tanpa i18n.
- Laporan harus bisa dihitung ulang dari data mentah, jadi jangan menyimpan total hasil rekap.
- Warna mengikuti token di PRD bagian 4.2: teal gelap `#0B4F4F` sebagai warna utama, latar mint muda, kartu putih membulat.
- Foto hanya bisa diakses lewat API yang butuh login, tidak pernah lewat path publik.
- Laporan diekspor dua cara: print/PDF (CSS print di frontend) dan Excel (.xlsx dari backend). Angka keduanya harus sama dengan tampilan layar.
- Online saja, tanpa mode offline. Server terpisah dari cash-tracker.
