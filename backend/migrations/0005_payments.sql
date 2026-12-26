CREATE TABLE payments (
  id BIGSERIAL PRIMARY KEY,
  do_id BIGINT NOT NULL REFERENCES delivery_orders(id) ON DELETE CASCADE,
  date DATE NOT NULL,
  amount BIGINT NOT NULL CHECK (amount > 0),
  method TEXT NOT NULL CHECK (method IN ('transfer','tunai','lainnya')),
  notes TEXT,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  created_by BIGINT REFERENCES users(id) ON DELETE SET NULL,
  updated_by BIGINT REFERENCES users(id) ON DELETE SET NULL
);
CREATE INDEX payments_do_idx ON payments (do_id);
