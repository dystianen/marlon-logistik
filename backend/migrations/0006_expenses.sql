CREATE TABLE expense_categories (
  id BIGSERIAL PRIMARY KEY,
  name TEXT NOT NULL,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE UNIQUE INDEX expense_categories_name_uq ON expense_categories (lower(name));
INSERT INTO expense_categories (name) VALUES
  ('Gaji'), ('Sewa'), ('Listrik & Air'), ('Telepon & Internet'), ('Lainnya');

CREATE TABLE expenses (
  id BIGSERIAL PRIMARY KEY,
  date DATE NOT NULL,
  category_id BIGINT NOT NULL REFERENCES expense_categories(id) ON DELETE RESTRICT,
  amount BIGINT NOT NULL CHECK (amount > 0),
  description TEXT,
  vehicle_id BIGINT REFERENCES vehicles(id) ON DELETE RESTRICT,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  created_by BIGINT REFERENCES users(id) ON DELETE SET NULL,
  updated_by BIGINT REFERENCES users(id) ON DELETE SET NULL
);
CREATE INDEX expenses_date_idx ON expenses (date);
CREATE INDEX expenses_vehicle_idx ON expenses (vehicle_id, date);
