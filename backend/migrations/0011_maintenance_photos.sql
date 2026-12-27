-- Foto maintenance (nota bengkel, bukti servis). Filenya di storage, sama seperti foto surat jalan.
CREATE TABLE maintenance_photos (
  id BIGSERIAL PRIMARY KEY,
  maintenance_id BIGINT NOT NULL REFERENCES maintenances(id) ON DELETE CASCADE,
  file_name TEXT NOT NULL,
  content_type TEXT NOT NULL,
  size INTEGER NOT NULL,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  created_by BIGINT REFERENCES users(id) ON DELETE SET NULL
);
CREATE INDEX maintenance_photos_maintenance_idx ON maintenance_photos (maintenance_id);
