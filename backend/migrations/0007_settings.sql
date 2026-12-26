CREATE TABLE settings (
  id SMALLINT PRIMARY KEY CHECK (id = 1),
  business_name TEXT NOT NULL DEFAULT 'Armada',
  address TEXT,
  phone TEXT
);
INSERT INTO settings (id) VALUES (1);
CREATE INDEX audit_user_idx ON audit_log (user_id, id);
