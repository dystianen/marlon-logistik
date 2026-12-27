-- Uang jalan kendaraan operasional: satu baris per perjalanan (tanggal, tujuan, jumlah).
-- Truk lintas tidak memakai ini; uang jalannya tercatat sebagai modal berangkat di DO.
CREATE TABLE operational_trips (
  id BIGSERIAL PRIMARY KEY,
  vehicle_id BIGINT NOT NULL REFERENCES vehicles(id) ON DELETE RESTRICT,
  date DATE NOT NULL,
  destination TEXT NOT NULL,
  amount BIGINT NOT NULL CHECK (amount >= 0),
  notes TEXT,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  created_by BIGINT REFERENCES users(id) ON DELETE SET NULL,
  updated_by BIGINT REFERENCES users(id) ON DELETE SET NULL
);
CREATE INDEX operational_trips_vehicle_idx ON operational_trips (vehicle_id, date);
CREATE INDEX operational_trips_date_idx ON operational_trips (date);
