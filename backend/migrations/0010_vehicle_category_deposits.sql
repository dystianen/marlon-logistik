-- Tipe armada: lintas (angkut DO) atau operasional (tidak pernah dipakai di DO).
ALTER TABLE vehicles
  ADD COLUMN category TEXT NOT NULL DEFAULT 'lintas'
  CHECK (category IN ('lintas', 'operasional'));

-- Deposit customer: uang yang disetor di muka. Saldo tidak disimpan; dihitung dari
-- total setoran dikurangi pembayaran DO dengan metode 'deposit'.
CREATE TABLE customer_deposits (
  id BIGSERIAL PRIMARY KEY,
  customer_id BIGINT NOT NULL REFERENCES customers(id) ON DELETE RESTRICT,
  date DATE NOT NULL,
  amount BIGINT NOT NULL CHECK (amount > 0),
  method TEXT NOT NULL CHECK (method IN ('transfer', 'tunai', 'lainnya')),
  notes TEXT,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  created_by BIGINT REFERENCES users(id) ON DELETE SET NULL,
  updated_by BIGINT REFERENCES users(id) ON DELETE SET NULL
);
CREATE INDEX customer_deposits_customer_idx ON customer_deposits (customer_id, date);

ALTER TABLE payments DROP CONSTRAINT payments_method_check;
ALTER TABLE payments ADD CONSTRAINT payments_method_check
  CHECK (method IN ('transfer', 'tunai', 'lainnya', 'deposit'));
