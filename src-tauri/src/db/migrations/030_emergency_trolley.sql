-- Emergency trolley: a third inventory stream, separate from pharmacy_items.
-- Every batch carries an expiry; stock never goes below zero.

-- What is allowed on the trolley (the par list).
CREATE TABLE trolley_items (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  name TEXT NOT NULL,
  generic_name TEXT,
  form TEXT,                          -- 'injection' | 'tablet' | 'syrup' | 'inhaler' | 'solution'
  strength TEXT,                      -- '1 mg/mL', '500 mg'
  unit TEXT NOT NULL DEFAULT 'ampoule',
  min_qty INTEGER NOT NULL DEFAULT 1 CHECK (min_qty >= 0),
  max_qty INTEGER NOT NULL DEFAULT 5 CHECK (max_qty >= 1),
  active INTEGER NOT NULL DEFAULT 1,
  created_at TEXT NOT NULL DEFAULT (datetime('now'))
);
CREATE UNIQUE INDEX idx_trolley_items_name ON trolley_items(name COLLATE NOCASE);

-- What is physically on the trolley, per batch.
CREATE TABLE trolley_stock (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  trolley_item_id INTEGER NOT NULL REFERENCES trolley_items(id),
  batch_no TEXT NOT NULL,
  expiry_on TEXT NOT NULL,            -- ISO date, required on the trolley
  qty INTEGER NOT NULL DEFAULT 0 CHECK (qty >= 0),
  source_pharmacy_item_id INTEGER REFERENCES pharmacy_items(id),  -- last restock's source
  restocked_at TEXT NOT NULL DEFAULT (datetime('now')),
  restocked_by INTEGER REFERENCES users(id),
  disposed_at TEXT,                   -- set when an expired batch is disposed
  disposed_by INTEGER REFERENCES users(id),
  UNIQUE (trolley_item_id, batch_no)
);
CREATE INDEX idx_trolley_stock_item ON trolley_stock(trolley_item_id);
CREATE INDEX idx_trolley_stock_expiry ON trolley_stock(expiry_on);
CREATE INDEX idx_trolley_stock_qty ON trolley_stock(qty);

-- Which patient got what.
CREATE TABLE trolley_consumption (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  trolley_stock_id INTEGER NOT NULL REFERENCES trolley_stock(id),
  visit_id INTEGER REFERENCES visits(id),      -- null for use outside a visit
  patient_name TEXT,                            -- required when visit_id is null
  qty INTEGER NOT NULL CHECK (qty > 0),
  consumed_at TEXT NOT NULL DEFAULT (datetime('now')),
  consumed_by INTEGER REFERENCES users(id),
  reason TEXT NOT NULL CHECK (reason IN ('emergency','routine','expired-disposal')),
  notes TEXT,
  visit_charge_id INTEGER REFERENCES visit_charges(id),
  CHECK (visit_id IS NOT NULL OR patient_name IS NOT NULL OR reason = 'expired-disposal')
);
CREATE INDEX idx_trolley_consumption_stock ON trolley_consumption(trolley_stock_id);
CREATE INDEX idx_trolley_consumption_visit ON trolley_consumption(visit_id);
CREATE INDEX idx_trolley_consumption_date ON trolley_consumption(consumed_at);

-- Restocks from the main pharmacy. The pharmacy batch is copied because
-- pharmacy_items.batch_no changes with later purchases.
CREATE TABLE trolley_restocks (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  trolley_stock_id INTEGER NOT NULL REFERENCES trolley_stock(id),
  qty INTEGER NOT NULL CHECK (qty > 0),
  from_pharmacy_item_id INTEGER NOT NULL REFERENCES pharmacy_items(id),
  from_pharmacy_batch_no TEXT,
  pharmacy_movement_id INTEGER REFERENCES pharmacy_movements(id),
  restocked_at TEXT NOT NULL DEFAULT (datetime('now')),
  restocked_by INTEGER REFERENCES users(id),
  notes TEXT
);
CREATE INDEX idx_trolley_restocks_stock ON trolley_restocks(trolley_stock_id);
CREATE INDEX idx_trolley_restocks_date ON trolley_restocks(restocked_at);

INSERT OR IGNORE INTO settings (key, value) VALUES
  ('trolley.expiry_warning_days', '90'),
  ('trolley.expiry_critical_days', '30');
