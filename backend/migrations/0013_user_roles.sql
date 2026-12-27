-- Tipe user: admin (bisa semua) atau staf (bisa input dan melihat semua, tapi hanya boleh
-- mengubah/menghapus data yang ia input sendiri dalam 24 jam). User lama tetap admin.
ALTER TABLE users ADD COLUMN role TEXT NOT NULL DEFAULT 'admin' CHECK (role IN ('admin', 'staf'));
