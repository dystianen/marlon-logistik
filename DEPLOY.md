# Deploy ke VPS (Ubuntu 24.04)

Target: VPS kecil (1 core, 2 GB RAM, 40 GB disk) dengan satu domain. Aplikasi berjalan sebagai tiga container: `db` (PostgreSQL 16), `backend` (Rust), dan `web` (Caddy + frontend). Caddy mengurus HTTPS otomatis (Let's Encrypt).

> Perintah di bawah dijalankan sebagai user dengan `sudo` di VPS. Docker Compose juga bisa dipakai menggantikan Podman: semua perintah `podman compose …` sama dengan `docker compose …`.

## 1. Prasyarat

- **Domain**: record **A** (misalnya `armada.domainanda.com`) mengarah ke IP VPS. Tunggu sampai `ping armada.domainanda.com` menjawab dengan IP VPS.
- **Email pengguna awal**: email pemilik dan admin (boleh email apa saja, tidak harus Gmail).

## 2. Siapkan server (sekali saja)

```sh
sudo apt update && sudo apt -y upgrade
sudo apt -y install podman podman-compose git openssl

# Swap 4 GB: build Rust butuh memori lebih dari 2 GB
sudo fallocate -l 4G /swapfile && sudo chmod 600 /swapfile
sudo mkswap /swapfile && sudo swapon /swapfile
echo '/swapfile none swap sw 0 0' | sudo tee -a /etc/fstab

# Firewall: hanya SSH, HTTP, HTTPS
sudo ufw allow OpenSSH && sudo ufw allow 80/tcp && sudo ufw allow 443/tcp && sudo ufw --force enable

# Podman rootless boleh membuka port 80/443
echo 'net.ipv4.ip_unprivileged_port_start=80' | sudo tee /etc/sysctl.d/99-unprivileged-ports.conf
sudo sysctl --system

# Container tetap jalan setelah logout / reboot
sudo loginctl enable-linger "$USER"
```

## 3. Ambil kode dan buat `.env`

```sh
git clone https://github.com/dystianen/marlon-logistik.git armada
cd armada
cp .env.example .env
```

Edit `.env`:

```sh
DOMAIN=armada.domainanda.com
POSTGRES_PASSWORD=<acak, panjang: openssl rand -base64 24>
INITIAL_USER_EMAILS=pemilik@gmail.com,admin@gmail.com
INITIAL_PASSWORD=<password awal, minimal 8 karakter>
```

Baris `COOKIE_SECURE`, `DEV_LOGIN`, `DATABASE_URL`, `BIND_ADDR`, dan `UPLOAD_DIR` boleh dibiarkan. `compose.yaml` menimpanya dengan nilai produksi (cookie aman, dev-login mati).

Foto surat jalan di Cloudflare R2 (disarankan):

1. Cloudflare dashboard → **R2** → **Create bucket**, misalnya `armada-foto`. Biarkan **private**: jangan aktifkan *Public access* atau *custom domain*. Foto hanya disajikan lewat API yang butuh login.
2. **R2** → **Manage API tokens** → **Create API token**, izin **Object Read & Write**, dibatasi ke bucket tadi.
3. Tambahkan ke `.env`:

```sh
R2_ACCOUNT_ID=<account id, terlihat di halaman R2>
R2_BUCKET=armada-foto
R2_ACCESS_KEY_ID=<access key id>
R2_SECRET_ACCESS_KEY=<secret access key>
```

Kalau salah satu kosong, foto disimpan di volume `uploads` di VPS. Log backend saat start menyebut mana yang dipakai (`photo storage: cloudflare r2` atau `photo storage: local folder`).

Sudah ada foto di volume `uploads` sebelum pindah ke R2? Nama filenya sama dengan key di bucket, jadi cukup salin isinya sekali, misalnya dengan `rclone copy` dari folder `uploads` ke bucket.

Notifikasi HP (opsional, tapi disarankan):

```sh
./scripts/vapid-keys.sh >> .env
```

Cukup satu baris `VAPID_PRIVATE_KEY`; kunci publik dihitung otomatis. Hapus baris `VAPID_PRIVATE_KEY=` yang kosong dari bagian atas `.env`, supaya tidak ada nilai ganda. `VAPID_SUBJECT` opsional (default `https://DOMAIN`).

## 4. Jalankan

```sh
podman compose up -d --build      # build pertama ±20–40 menit di 1 core
podman compose ps                 # db, backend, web harus "Up"
curl https://armada.domainanda.com/healthz   # → ok
```

Buka `https://armada.domainanda.com`, lalu masuk dengan email dari `INITIAL_USER_EMAILS` dan password `INITIAL_PASSWORD`. **Segera ganti password** masing-masing di menu **Pengaturan → Pengguna** (ikon kunci). Nama usaha, alamat, dan pengguna lain diatur dari menu **Pengaturan**.

## 5. Backup harian

```sh
mkdir -p ~/backups
crontab -e
# tambahkan:
0 2 * * * cd ~/armada && ./scripts/backup.sh ~/backups/armada >> ~/backups/backup.log 2>&1
```

Script menyimpan 14 backup terbaru (database `.dump` + foto `.tar.gz`). Kalau memakai R2, arsip foto akan kosong karena foto ada di bucket. Cloudflare menyimpannya dengan redundansi, tapi untuk salinan cadangan sendiri pakai `rclone sync` dari bucket ke tempat lain. **Salin juga ke luar VPS** secara berkala, misalnya `rsync`/`rclone` ke penyimpanan lain.

Restore:

```sh
podman compose exec -T db pg_restore -U armada -d armada --clean --if-exists < armada-YYYYmmdd-HHMM.dump
podman compose exec -T backend tar xzf - -C /data < armada-uploads-YYYYmmdd-HHMM.tar.gz
```

## 6. Update ke versi baru

```sh
cd ~/armada
git pull
podman compose up -d --build
```

Migrasi database berjalan otomatis saat backend start. Data (volume `pgdata`, `uploads`, dan bucket R2) tidak tersentuh.

## Pemecahan masalah

| Gejala | Cek |
|---|---|
| HTTPS gagal / sertifikat tidak terbit | DNS sudah mengarah ke VPS? Port 80 dan 443 terbuka? Lihat `podman compose logs web` |
| "Email atau password salah" | Emailnya terdaftar di `INITIAL_USER_EMAILS` atau di Pengaturan? Pengguna lama tanpa password mendapat `INITIAL_PASSWORD` saat backend start. Lupa password: pengguna lain bisa menggantinya di Pengaturan |
| "Terlalu banyak percobaan masuk" | 5 kali salah berturut-turut mengunci email itu 15 menit. Tunggu, atau restart backend |
| Build berhenti / terkena OOM | Swap aktif? (`swapon --show`) |
| Backend tidak start | `podman compose logs backend` (biasanya `.env` belum lengkap) |
| Notifikasi HP tidak muncul | `VAPID_PRIVATE_KEY` terisi dan HTTPS aktif? `curl https://DOMAIN/api/push/key` harus berisi kunci, bukan `null`. Pengguna sudah menekan "Aktifkan notifikasi" di perangkatnya? |

## Kebutuhan sumber daya

Saat berjalan, total RAM sekitar 0,5 GB: Postgres dibatasi lewat `compose.yaml`, backend ±30 MB, Caddy ±30 MB. Disk: database beberapa puluh MB per tahun, foto surat jalan sekitar 1 GB per tahun untuk 10 foto per hari.
