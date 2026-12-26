CREATE TABLE customers (
  id BIGSERIAL PRIMARY KEY,
  name TEXT NOT NULL,
  phone TEXT,
  address TEXT,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  created_by BIGINT REFERENCES users(id) ON DELETE SET NULL,
  updated_by BIGINT REFERENCES users(id) ON DELETE SET NULL
);
CREATE UNIQUE INDEX customers_name_uq ON customers (lower(name));

CREATE TABLE delivery_orders (
  id BIGSERIAL PRIMARY KEY,
  number TEXT NOT NULL UNIQUE,
  date DATE NOT NULL,
  vehicle_id BIGINT NOT NULL REFERENCES vehicles(id) ON DELETE RESTRICT,
  customer_id BIGINT NOT NULL REFERENCES customers(id) ON DELETE RESTRICT,
  origin TEXT,
  destination TEXT,
  price BIGINT NOT NULL CHECK (price >= 0),
  departure_cost BIGINT NOT NULL DEFAULT 0 CHECK (departure_cost >= 0),
  loading_fee BIGINT NOT NULL DEFAULT 0 CHECK (loading_fee >= 0),
  status TEXT NOT NULL DEFAULT 'dibuat' CHECK (status IN ('dibuat','berangkat','batal')),
  cancel_reason TEXT,
  notes TEXT,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  created_by BIGINT REFERENCES users(id) ON DELETE SET NULL,
  updated_by BIGINT REFERENCES users(id) ON DELETE SET NULL
);
CREATE INDEX delivery_orders_date_idx ON delivery_orders (date);
CREATE INDEX delivery_orders_vehicle_idx ON delivery_orders (vehicle_id, date);
CREATE INDEX delivery_orders_customer_idx ON delivery_orders (customer_id);

CREATE TABLE do_items (
  id BIGSERIAL PRIMARY KEY,
  do_id BIGINT NOT NULL REFERENCES delivery_orders(id) ON DELETE CASCADE,
  name TEXT NOT NULL,
  qty NUMERIC(12,2) NOT NULL CHECK (qty > 0),
  unit TEXT NOT NULL,
  position SMALLINT NOT NULL
);
CREATE INDEX do_items_do_idx ON do_items (do_id, position);
