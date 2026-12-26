CREATE TABLE receipts (
  id BIGSERIAL PRIMARY KEY,
  do_id BIGINT NOT NULL UNIQUE REFERENCES delivery_orders(id) ON DELETE CASCADE,
  date DATE NOT NULL,
  receiver_name TEXT NOT NULL,
  unloading_fee BIGINT NOT NULL DEFAULT 0 CHECK (unloading_fee >= 0),
  delivery_note_number TEXT,
  notes TEXT,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  created_by BIGINT REFERENCES users(id) ON DELETE SET NULL,
  updated_by BIGINT REFERENCES users(id) ON DELETE SET NULL
);

CREATE TABLE receipt_items (
  id BIGSERIAL PRIMARY KEY,
  receipt_id BIGINT NOT NULL REFERENCES receipts(id) ON DELETE CASCADE,
  do_item_id BIGINT NOT NULL REFERENCES do_items(id) ON DELETE CASCADE,
  qty_received NUMERIC(12,2) NOT NULL CHECK (qty_received >= 0),
  UNIQUE (receipt_id, do_item_id)
);

CREATE TABLE receipt_photos (
  id BIGSERIAL PRIMARY KEY,
  receipt_id BIGINT NOT NULL REFERENCES receipts(id) ON DELETE CASCADE,
  file_name TEXT NOT NULL,
  content_type TEXT NOT NULL,
  size INTEGER NOT NULL,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  created_by BIGINT REFERENCES users(id) ON DELETE SET NULL
);
CREATE INDEX receipt_photos_receipt_idx ON receipt_photos (receipt_id);
