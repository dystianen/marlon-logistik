CREATE TABLE vehicles (
  id BIGSERIAL PRIMARY KEY,
  plate TEXT NOT NULL,
  kind TEXT,
  year SMALLINT,
  notes TEXT,
  active BOOLEAN NOT NULL DEFAULT true,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  created_by BIGINT REFERENCES users(id) ON DELETE SET NULL,
  updated_by BIGINT REFERENCES users(id) ON DELETE SET NULL
);
CREATE UNIQUE INDEX vehicles_plate_uq ON vehicles (upper(replace(plate, ' ', '')));

CREATE TABLE maintenances (
  id BIGSERIAL PRIMARY KEY,
  vehicle_id BIGINT NOT NULL REFERENCES vehicles(id) ON DELETE RESTRICT,
  date DATE NOT NULL,
  description TEXT NOT NULL,
  cost BIGINT NOT NULL CHECK (cost >= 0),
  workshop TEXT,
  odometer INTEGER,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  created_by BIGINT REFERENCES users(id) ON DELETE SET NULL,
  updated_by BIGINT REFERENCES users(id) ON DELETE SET NULL
);
CREATE INDEX maintenances_vehicle_idx ON maintenances (vehicle_id, date);
CREATE INDEX maintenances_date_idx ON maintenances (date);

CREATE TABLE vehicle_taxes (
  id BIGSERIAL PRIMARY KEY,
  vehicle_id BIGINT NOT NULL REFERENCES vehicles(id) ON DELETE RESTRICT,
  kind TEXT NOT NULL CHECK (kind IN ('stnk_tahunan','stnk_5_tahunan','kir','lainnya')),
  due_date DATE NOT NULL,
  paid_date DATE,
  cost BIGINT NOT NULL DEFAULT 0 CHECK (cost >= 0),
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  created_by BIGINT REFERENCES users(id) ON DELETE SET NULL,
  updated_by BIGINT REFERENCES users(id) ON DELETE SET NULL
);
CREATE INDEX vehicle_taxes_vehicle_idx ON vehicle_taxes (vehicle_id, due_date);
CREATE INDEX vehicle_taxes_paid_idx ON vehicle_taxes (paid_date);
