# Armada

Armada adalah aplikasi pembukuan untuk usaha angkutan truk. Isinya data truk, maintenance, pajak kendaraan, DO, penerimaan barang (dengan foto surat jalan), pembayaran customer, piutang, pengeluaran bulanan, dan laporan yang bisa dicetak ke PDF atau diunduh sebagai Excel.

Spesifikasi lengkap ada di [PRD.md](PRD.md). **Panduan deploy ke VPS: [DEPLOY.md](DEPLOY.md).** Konteks untuk pengembang dan agen ada di [CLAUDE.md](CLAUDE.md).

## Arsitektur

- **Backend** (`backend/`): satu binary Rust (axum) dengan REST API `/api/*`. Database PostgreSQL 16 lewat sqlx, migrasi berjalan otomatis saat start. Foto surat jalan disimpan di bucket Cloudflare R2 private kalau `R2_*` diisi, atau di folder `UPLOAD_DIR` kalau tidak (dev lokal).
- **Frontend** (`frontend/`): SPA Vue 3 + Vite + TypeScript + Tailwind, bisa di-install sebagai PWA.
- **Produksi**: Caddy menyajikan SPA (HTTPS otomatis) dan meneruskan `/api` serta `/healthz` ke backend. Semua berjalan sebagai container Podman (`db`, `backend`, `web`) lewat `compose.yaml`.

## Setup dev

Prasyarat: Podman, Rust (stable), Node 22+.

```sh
podman machine start          # hanya macOS
./scripts/dev-db.sh           # Postgres 16 di localhost:5433 (tidak bentrok dengan cash-tracker)
cp .env.example .env          # lalu sesuaikan
```

Jalankan backend dan frontend di dua terminal:

```sh
cd backend && set -a && . ../.env && set +a && cargo run
cd frontend && npm install && npm run dev      # http://localhost:5173
```

Isi `INITIAL_PASSWORD` di `.env` supaya pengguna dev yang belum punya password bisa masuk lewat halaman login.

### Tes

```sh
cd backend && DATABASE_URL=postgres://armada:armada@localhost:5433/armada cargo test
cd frontend && npm test && npm run typecheck && npm run lint
```

## Pengguna dan login

- Login memakai **email + password**. Password disimpan sebagai hash Argon2. Lima kali salah berturut-turut mengunci email itu selama 15 menit.
- Hanya email yang terdaftar yang bisa masuk. Saat database masih kosong, email di `INITIAL_USER_EMAILS` (dipisah koma) didaftarkan otomatis. Pengguna yang belum punya password mendapat `INITIAL_PASSWORD` saat backend start.
- Tambah, hapus, dan ganti password pengguna dari menu **Pengaturan**. Mengganti password mengeluarkan pengguna itu dari perangkat lain.
- Pemilik dan admin punya akses yang sama. Semua perubahan tercatat di **Riwayat perubahan**.

## Deploy ke server baru

Aplikasi ini memakai server sendiri, terpisah dari cash-tracker, karena Caddy-nya memegang port 80/443.

1. Arahkan DNS domain (record A) ke IP server.
2. Pasang Podman dan `podman-compose`, lalu clone repo ini.
3. Buat `.env`:
   ```sh
   DOMAIN=armada.contoh.com
   POSTGRES_PASSWORD=<acak, panjang>
   INITIAL_USER_EMAILS=pemilik@gmail.com,admin@gmail.com
   INITIAL_PASSWORD=<password awal>
   ```
4. Jalankan:
   ```sh
   podman compose up -d --build
   curl https://armada.contoh.com/healthz     # → ok
   ```
5. Buka domain, masuk dengan email terdaftar dan `INITIAL_PASSWORD`, lalu ganti password di **Pengaturan**.

Untuk update, jalankan `git pull && podman compose up -d --build`. Migrasi database berjalan sendiri.

## Notifikasi HP (Web Push)

Lonceng notifikasi selalu aktif. Untuk notifikasi yang muncul di layar HP:

```sh
./scripts/vapid-keys.sh >> .env      # lalu ganti VAPID_SUBJECT dengan email Anda
podman compose up -d                 # restart backend
```

Setiap pengguna menekan **Aktifkan notifikasi di perangkat ini** di Pengaturan (sekali per HP atau browser). Di iPhone, Armada harus di-install dulu ke Layar Utama (iOS 16.4+). Kunci VAPID jangan diganti setelah dipakai, karena semua perangkat harus mengaktifkan ulang.

## Backup dan restore

```sh
./scripts/backup.sh /srv/backups/armada     # database (.dump) + foto (.tar.gz), menyimpan 14 terbaru
```

Jadwalkan harian lewat cron, misalnya `0 2 * * * cd /srv/armada && ./scripts/backup.sh /srv/backups/armada`.

Restore:

```sh
podman compose exec -T db pg_restore -U armada -d armada --clean --if-exists < armada-YYYYmmdd-HHMM.dump
podman compose exec -T backend tar xzf - -C /data < armada-uploads-YYYYmmdd-HHMM.tar.gz
```
