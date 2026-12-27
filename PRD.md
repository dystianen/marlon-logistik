# PRD — Armada (Pembukuan Usaha Angkutan Truk)

> Nama sementara: **Armada** · Versi: 1.0 (draf) · Tanggal: 26 Des 2026
> Sumber kebutuhan: catatan tulisan tangan pemilik (8 poin) + diskusi lanjutan.
> Stack mengikuti cash-tracker (`~/Dev/cash-tracker`): Rust (axum, sqlx) + PostgreSQL 16 + Vue 3, di-deploy dengan Podman + Caddy.

---

## 1. Latar Belakang dan Tujuan

Usaha angkutan truk saat ini mencatat armada, biaya, dan DO secara manual. Pemilik ingin tahu **untung-rugi per DO, per truk, dan per bulan** tanpa merekap dari nota dan buku.

Aplikasi ini adalah pembukuan sederhana untuk satu usaha. Pemilik mengisi data dari HP di lapangan, admin mengecek dan melengkapi dari desktop. Keduanya punya akses yang sama.

### Kebutuhan asli (catatan pemilik)
1. Unit kendaraan
2. Maintenance (keterangan)
3. Biaya maintenance
4. Pajak kendaraan
5. Laporan (bisa di-print)
6. Pengeluaran bulanan
7. DO: harga (Rp), jasa muat, modal DO (Rp), daftar barang + qty
8. Penerimaan: barang sampai di customer, jasa bongkar

### Ukuran keberhasilan
- Pemilik bisa membuat DO atau mencatat penerimaan dari HP dalam waktu **kurang dari 1 menit**.
- Laporan bulanan bisa dicetak atau diunduh sebagai PDF dan Excel tanpa diolah lagi.
- Angka di laporan **selalu sama** dengan jumlah data DO, maintenance, pajak, dan pengeluaran pada periode yang sama.

### Goals
- Data armada lengkap dengan riwayat maintenance dan pajak, plus pengingat pajak yang hampir jatuh tempo.
- DO dari dibuat sampai lunas, dengan laba per DO.
- Penerimaan barang sebagai bukti sampai, termasuk foto surat jalan yang sudah ditandatangani.
- Piutang customer terlihat jelas.
- Laporan laba-rugi bulanan, per truk, dan per DO yang bisa dicetak (PDF) dan diekspor ke Excel.

### Non-goals (tidak dikerjakan di versi ini)
- Akun untuk sopir, peran, atau langkah persetujuan.
- Lebih dari satu perusahaan (multi-tenant).
- Integrasi dengan sistem surat jalan yang sudah ada. Di sini cukup nomor dan foto surat jalan.
- Pembuatan faktur atau invoice, akuntansi berpasangan (debit/kredit), atau pajak usaha (PPN/PPh).
- Bot Telegram, input bahasa natural, OCR, dan multi-bahasa (aplikasi hanya Bahasa Indonesia).
- Enkripsi data per kolom seperti di cash-tracker.

### Anti-goals (gagal walau secara teknis jalan)
- Input di HP lebih repot daripada menulis di buku.
- Angka di laporan tidak cocok dengan data aslinya, sehingga pemilik kembali merekap manual.
- Data bisa berubah atau hilang tanpa jejak siapa yang mengubah.

---

## 2. Pengguna dan Perangkat

| Pengguna | Perangkat | Pekerjaan utama |
|---|---|---|
| Pemilik | HP | Membuat DO, menandai berangkat, mencatat penerimaan dan foto surat jalan, mencatat biaya di lapangan |
| Admin | Desktop | Mengecek dan merapikan data, mencatat pembayaran, pengeluaran bulanan, dan mencetak laporan |

- Akses keduanya **sama persis**. Tidak ada peran.
- Login dengan **email + password**. Hanya email yang terdaftar di daftar pengguna yang bisa masuk. Pengguna pertama diambil dari env `INITIAL_USER_EMAILS` dengan password awal dari `INITIAL_PASSWORD`. Setelah itu daftar pengguna dan password dikelola di halaman Pengaturan.
- Semua perubahan tercatat di **riwayat perubahan**: siapa, kapan, data apa, dan nilai sebelum dan sesudahnya.

---

## 3. Fitur

### 3.1 Kendaraan (poin 1)
- Data truk: **plat nomor** (unik), jenis/merk, tahun, catatan, status aktif/nonaktif, dan **tipe armada**.
- **Tipe armada:** **Lintas** (truk pengangkut, dipakai di DO; default) atau **Operasional** (kendaraan untuk keperluan operasional, **tidak pernah dipakai di DO**). Kendaraan operasional tetap punya maintenance, pajak, dan pengeluaran. Di laporan per truk dan halaman detailnya, kendaraan operasional hanya menampilkan biaya. Kendaraan yang sudah punya DO tidak bisa diubah menjadi operasional.
- Truk yang nonaktif atau operasional tidak muncul di pilihan DO baru, tapi datanya tetap ada di laporan.
- Halaman daftar kendaraan dipisah menjadi dua bagian: **Lintas** dan **Operasional**, masing-masing dengan jumlahnya. Filter Aktif/Semua berlaku untuk keduanya.
- Halaman detail truk berisi riwayat maintenance, pajak, daftar DO, dan ringkasan laba truk itu.

### 3.2 Maintenance dan biayanya (poin 2 dan 3)
- Satu catatan berisi: truk, tanggal, **keterangan** (mis. "ganti oli + filter"), **biaya** (Rp), nama bengkel (opsional), odometer (opsional).
- Biaya maintenance masuk ke laporan sebagai biaya truk tersebut, sesuai tanggalnya.
- **Foto nota/bukti** (boleh lebih dari satu) bisa dilampirkan ke catatan maintenance. Aturan fotonya sama dengan foto surat jalan: dikompres di HP, disimpan private, hanya bisa dibuka lewat API yang butuh login, dan ikut terhapus kalau catatan maintenance dihapus. Saat mencatat maintenance baru, form tetap terbuka setelah disimpan supaya foto bisa langsung ditambahkan.

### 3.3 Pajak kendaraan (poin 4)
- Satu catatan berisi: truk, jenis (**STNK tahunan**, **STNK 5 tahunan**, **KIR**, Lainnya), tanggal jatuh tempo, tanggal bayar (kosong = belum bayar), biaya.
- **Pengingat:** pajak yang jatuh tempo dalam **30 hari** atau sudah lewat dan belum dibayar muncul di Beranda.
- Saat pajak ditandai sudah dibayar, aplikasi menawarkan membuat catatan untuk periode berikutnya (jatuh tempo +1 tahun, +5 tahun untuk STNK 5 tahunan, atau +6 bulan untuk KIR).
- Biaya pajak masuk ke laporan sesuai **tanggal bayar**.

### 3.4 Customer
- Data customer: nama, telepon (opsional), alamat (opsional).
- Bisa dibuat langsung dari form DO (ketik nama baru, langsung tersimpan).
- **Deposit:** customer bisa menyetor uang di muka. Setoran berisi tanggal, jumlah, metode (Transfer/Tunai/Lainnya), dan catatan. **Saldo deposit** = total setoran − pembayaran DO yang diambil dari deposit; saldo tidak disimpan, selalu dihitung dari data mentah.
- Deposit **dipakai otomatis**, tanpa konfirmasi:
  - saat penerimaan DO customer itu disimpan, sisa tagihan DO langsung dibayar dari deposit sejauh saldonya cukup (sebagian kalau kurang);
  - saat setoran baru dicatat (atau dinaikkan) sementara masih ada DO yang sudah diterima tapi belum lunas, saldo langsung dipakai untuk DO tersebut, mulai dari yang **paling lama diterima**. *(keputusan builder)*
- Pemakaian deposit tercatat sebagai pembayaran DO dengan metode **Deposit**, bertanggal hari diterima (atau tanggal setoran, mana yang lebih akhir). Pembayaran ini tidak bisa diedit, hanya dihapus; kalau dihapus, uangnya kembali ke saldo deposit.
- Setoran yang sudah terpakai tidak bisa dihapus atau dikurangi di bawah jumlah yang terpakai. DO yang sudah dibayar dari deposit tidak bisa diganti customernya.
- Tidak ada pengembalian (refund) deposit. Kalau salah catat, setoran diedit atau dihapus.
- Deposit bukan pendapatan. Pendapatan tetap dihitung dari harga DO.

### 3.5 DO (poin 7)
**Isi DO**
| Field | Keterangan |
|---|---|
| Nomor DO | Otomatis `DO-YYMM-NNN` (urut per bulan), boleh diubah manual, unik |
| Tanggal DO | Default hari ini |
| Truk | Dipilih dari truk aktif bertipe Lintas |
| Customer | Dipilih atau dibuat baru |
| Asal → Tujuan | Teks bebas |
| Daftar barang | Satu atau lebih baris: nama barang, qty, satuan (sak, ton, unit, dll.) |
| Harga | Total ongkos angkut yang ditagih ke customer (Rp) |
| Modal berangkat | Uang yang dikeluarkan saat truk berangkat (uang jalan, solar, dll.) (Rp) |
| Jasa muat | Upah muat barang ke truk, dibayar ke orang (Rp) |
| Catatan | Opsional |

**Status DO**
```
Dibuat → Berangkat → Diterima → Lunas
              (bisa juga: Batal)
```
- **Berangkat** ditandai manual (satu tombol).
- **Diterima** otomatis saat penerimaan disimpan.
- **Lunas** otomatis saat DO sudah diterima dan total pembayaran ≥ harga.
- **Batal** manual, dengan alasan. Hanya bisa dilakukan selama DO **belum punya penerimaan dan belum punya pembayaran** (hapus dulu kalau memang salah catat). Harga DO yang batal tidak dihitung sebagai pendapatan, tapi **modal berangkat dan jasa muat yang sudah terisi tetap dihitung sebagai biaya**, karena uangnya sudah keluar. Kalau memang belum keluar, isi 0. *(keputusan builder)*
- Status pembayaran (Belum bayar / Sebagian / Lunas) juga ditampilkan terpisah, karena customer bisa bayar sebelum barang sampai.

**Laba DO**
```
Laba DO = Harga − Modal berangkat − Jasa muat − Jasa bongkar
```
Sebelum ada penerimaan, jasa bongkar dianggap 0 dan laba ditandai "sementara".

### 3.6 Penerimaan (poin 8)
- **Satu DO punya satu penerimaan** (satu kali bongkar).
- Dibuat dari halaman DO dengan tombol **"Catat Penerimaan"**. Data DO tidak diinput ulang.

| Field | Keterangan |
|---|---|
| Tanggal diterima | Default hari ini |
| Nama penerima | Orang di pihak customer yang menerima dan tanda tangan |
| Qty diterima per barang | Default sama dengan qty DO. Selisih dihitung dan ditampilkan otomatis |
| Jasa bongkar | Upah bongkar, dibayar ke orang (Rp) |
| Nomor surat jalan | Nomor dari sistem surat jalan yang terpisah |
| Foto surat jalan | Satu atau lebih foto surat jalan yang sudah ditandatangani |
| Catatan | Mis. "2 sak sobek" |

- Penerimaan bisa diedit atau dihapus. Kalau dihapus, status DO kembali ke Berangkat.
- DO dengan selisih qty diberi tanda supaya mudah dicari.

### 3.7 Pembayaran customer
- Dicatat per DO: tanggal, jumlah, metode (Transfer/Tunai/Lainnya), catatan. Metode **Deposit** hanya dibuat otomatis oleh aplikasi (lihat 3.4).
- Satu DO bisa dibayar beberapa kali (cicilan). Kalau customer transfer sekali untuk beberapa DO, admin mencatatnya sebagai pembayaran terpisah di masing-masing DO.
- **Piutang** = DO berstatus **Diterima** (barang sudah sampai) yang pembayarannya masih kurang dari harga. Nilainya adalah sisa tagihan, dan umurnya dihitung dari tanggal diterima. DO yang belum sampai tidak dihitung sebagai piutang. Kalau DO yang belum sampai sudah dibayar sebagian, pembayarannya tampil sebagai "uang muka" di DO itu. *(keputusan builder)*
- Pembayaran melebihi harga ditolak dengan pesan yang jelas.

### 3.8 Pengeluaran bulanan (poin 6)
- Biaya umum usaha yang tidak terkait DO tertentu: tanggal, **kategori**, jumlah, keterangan, truk (opsional, kalau biayanya untuk truk tertentu).
- Kategori awal: Gaji, Sewa, Listrik & Air, Telepon & Internet, Lainnya. Kategori bisa ditambah atau diubah di Pengaturan.

### 3.9 Laporan (poin 5)
Semua laporan memakai filter **periode** (default bulan ini, bisa pilih bulan lain atau rentang tanggal) dan bisa diekspor dengan dua cara:
- **Print / PDF:** tampilan cetak khusus (kop nama usaha, A4, tanpa menu). "Simpan PDF" memakai fitur print browser.
- **Excel (.xlsx):** file dibuat di backend (`rust_xlsxwriter`, seperti cash-tracker). Satu sheet per laporan, angka disimpan sebagai angka (bukan teks), dengan baris total. Ekspor "semua laporan" menghasilkan satu file dengan sheet a–e.

**a. Laba-rugi periode**
```
Pendapatan DO                         (harga DO, menurut tanggal DO)
− Biaya DO (modal + jasa muat + jasa bongkar)
= Laba kotor DO
− Maintenance                         (menurut tanggal maintenance)
− Pajak kendaraan                     (menurut tanggal bayar)
− Pengeluaran bulanan                 (menurut tanggal pengeluaran)
= Laba bersih
```
Untuk DO yang batal, harganya tidak dihitung, tapi modal berangkat dan jasa muatnya tetap masuk biaya DO. DO yang belum diterima tetap dihitung, dengan catatan jumlah DO yang labanya masih sementara.

**b. Per truk**: untuk setiap truk, jumlah DO, pendapatan, biaya DO, maintenance, pajak, pengeluaran yang terkait truk itu, dan laba truk.

**c. Daftar DO**: semua DO dalam periode dengan harga, rincian biaya, laba, status, dan status pembayaran.

**d. Piutang**: DO yang belum lunas per customer, dengan total dan umur piutang.

**e. Pengeluaran**: maintenance, pajak, dan pengeluaran bulanan dalam periode, dikelompokkan per jenis atau kategori.

### 3.10 Beranda
- Kartu utama: **laba bulan ini**.
- Ringkasan: DO yang sedang jalan (Berangkat), DO belum lunas (beserta total piutang), pajak yang hampir atau sudah jatuh tempo.
- Aksi cepat: **+ DO**, **Catat Penerimaan** (memilih dari DO yang statusnya Berangkat), **+ Biaya** (maintenance / pajak / pengeluaran), **+ Pembayaran**.
- Daftar DO terbaru.

### 3.11 Pengaturan
- Nama usaha, alamat, dan telepon untuk kop cetak.
- Daftar pengguna (tambah atau hapus email).
- Kategori pengeluaran.
- Riwayat perubahan (bisa difilter per data atau per pengguna).

---

## 4. Tampilan

### 4.1 Responsif
- **HP (< 768px):** menu bawah dengan Beranda, DO, Kendaraan, Laporan, dan Lainnya (Customer, Pengeluaran, Pengaturan). Form satu kolom, tombol dan input besar, input Rupiah dengan pemisah ribuan otomatis, dan tombol simpan menempel di bawah layar.
- **Desktop (≥ 1024px):** sidebar kiri, tabel lebar dengan filter, pencarian, dan sorting. Detail dibuka di panel atau halaman.
- **PWA:** bisa di-install ke layar utama HP, seperti cash-tracker.

### 4.2 Sistem warna (dari referensi pemilik)
| Token | Nilai awal | Pemakaian |
|---|---|---|
| `primary-900` | `#0B4F4F` | Kartu utama, header, tombol utama |
| `primary-700` | `#11696A` | Hover, ikon aktif |
| `primary-100` | `#DCEFEC` | Latar chip dan badge |
| `bg` | `#EEF5F4` | Latar halaman (mint/abu sangat muda) |
| `surface` | `#FFFFFF` | Kartu |
| `text` | `#14302F` | Teks utama |
| `muted` | `#6B807E` | Teks sekunder |
| `success` / `warning` / `danger` | hijau / kuning-oranye / merah | Status lunas, jatuh tempo, selisih atau batal |

- Kartu putih dengan sudut membulat besar (16–20px) dan bayangan lembut.
- Kartu utama teal gelap dengan teks putih.
- Ikon garis tipis (lucide), dengan tombol panah bulat di kartu yang bisa diklik.
- Font sans-serif yang bersih.

Desain detail layar HP dan desktop diserahkan ke builder, mengikuti arah ini.

---

## 5. Keputusan Teknis

| # | Topik | Keputusan |
|---|---|---|
| 1 | Repo | **Repo baru** (`~/Dev/armada`), mengambil pola dari cash-tracker seperlunya (opsi B, dipilih pemilik) |
| 2 | Backend | Rust + axum + sqlx, PostgreSQL 16, migrasi otomatis saat start, REST `/api/*` |
| 3 | Frontend | Vue 3 + Vite + TypeScript + vue-query + pinia + vue-router, ikon lucide |
| 4 | Login | Email + password (hash Argon2id), kunci 15 menit setelah 5 kali salah, cookie session, daftar email yang diizinkan. Dev login (API saja) untuk test |
| 5 | Uang | Integer Rupiah (`BIGINT`), tanpa desimal |
| 6 | Foto | Dikompres di browser (sisi terpanjang ±1600px, JPEG), maks. 10 MB per foto, disimpan di bucket Cloudflare R2 private (atau volume disk `uploads` kalau R2 tidak dikonfigurasi), dan hanya bisa diakses lewat API yang butuh login |
| 7 | Hapus data | Data dihapus permanen setelah konfirmasi, dan isinya tetap tersimpan di riwayat perubahan |
| 8 | Deploy | Podman compose: `db`, `backend`, `web` (Caddy + SPA statis), ditambah bucket Cloudflare R2 untuk foto (fallback volume `uploads`) |
| 9 | Backup | Script `pg_dump` + arsip folder `uploads`; foto di R2 disalin dengan `rclone` |
| 10 | Bahasa | Bahasa Indonesia saja, tanpa i18n |
| 11 | Koneksi | **Online saja** (sinyal biasanya ada). PWA bisa di-install, tapi tanpa mode offline atau antrean sinkron |
| 12 | Server | **Server sendiri**, terpisah dari cash-tracker. Caddy milik Armada memegang port 80/443. Domain dan password awal diisi lewat `.env` |
| 13 | Data awal | Tidak ada fitur impor. Truk, pajak, dan DO lama yang belum lunas diinput manual. Semua tanggal boleh di masa lalu *(keputusan builder)* |

### Pendekatan yang dipertimbangkan
| Opsi | Kelebihan | Kekurangan | Keputusan |
|---|---|---|---|
| A. Salin repo cash-tracker lalu buang yang tidak dipakai | Paling cepat jalan | Banyak sisa fitur tidak relevan (Telegram, grup, enkripsi, parser) yang bikin bingung saat perawatan | Tidak dipilih |
| **B. Repo baru, ambil pola cash-tracker seperlunya** | Kode bersih dan relevan, pola tetap familiar | Awalnya sedikit lebih lama | **Dipilih** |
| C. Satu repo untuk dua aplikasi dengan kode bersama | Login ditulis sekali | Dua aplikasi yang tidak berhubungan jadi saling terikat, deploy rumit | Tidak dipilih |

---

## 6. Model Data (gambaran)

```
users              id, email (unik), name, created_at
sessions           id, user_id, expires_at
vehicles           id, plate (unik), kind, year, notes, active, category (lintas|operasional)
maintenances       id, vehicle_id, date, description, cost, workshop, odometer
maintenance_photos id, maintenance_id, file_name, content_type, size, created_at, created_by
vehicle_taxes      id, vehicle_id, kind, due_date, paid_date, cost
customers          id, name, phone, address
customer_deposits  id, customer_id, date, amount, method, notes
delivery_orders    id, number (unik), date, vehicle_id, customer_id, origin, destination,
                   price, departure_cost, loading_fee, status, cancel_reason, notes
do_items           id, do_id, name, qty, unit, position
receipts           id, do_id (unik), date, receiver_name, unloading_fee,
                   delivery_note_number, notes
receipt_items      id, receipt_id, do_item_id, qty_received
receipt_photos     id, receipt_id, file_path, content_type, size
payments           id, do_id, date, amount, method (transfer|tunai|lainnya|deposit), notes
expense_categories id, name
expenses           id, date, category_id, amount, description, vehicle_id (opsional)
settings           business_name, address, phone
audit_log          id, user_id, at, entity, entity_id, action, before (json), after (json)
```
Semua tabel data punya `created_at`, `updated_at`, `created_by`, dan `updated_by`. Qty memakai `NUMERIC` supaya bisa pecahan (mis. 12,5 ton).

---

## 7. Yang Diserahkan ke Builder
- Tata letak detail setiap layar HP dan desktop, mengikuti bagian 4.
- Struktur modul backend dan frontend, mengikuti pola cash-tracker.
- Pesan validasi dan teks UI.
- Format detail halaman cetak.

## 8. Backlog (setelah versi ini)
- Satu pembayaran untuk banyak DO sekaligus.
- Cetak tagihan ke customer.
- Laporan konsumsi solar per truk.
