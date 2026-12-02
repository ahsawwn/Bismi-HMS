-- Night pharmacy: a 23:00 -> 08:00 cycle, separate from the business shift.
-- Stock moves from the main pharmacy into the night cupboard when a cycle
-- opens and what is left goes back when it closes. Every night batch keeps
-- the main item's batch number and expiry. All night stamps are local time.

-- The night list. Each entry restocks from exactly one main-pharmacy item.
CREATE TABLE night_pharmacy_items (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  pharmacy_item_id INTEGER NOT NULL UNIQUE REFERENCES pharmacy_items(id),
  name TEXT NOT NULL,
  generic_name TEXT,
  form TEXT,
  strength TEXT,
  unit TEXT NOT NULL DEFAULT 'pcs',
  reorder_par INTEGER NOT NULL DEFAULT 10 CHECK (reorder_par >= 0),  -- target qty each night
  max_par INTEGER NOT NULL DEFAULT 20 CHECK (max_par >= 1),
  sale_price_paise INTEGER NOT NULL DEFAULT 0 CHECK (sale_price_paise >= 0),
  active INTEGER NOT NULL DEFAULT 1,
  created_at TEXT NOT NULL DEFAULT (datetime('now', 'localtime'))
);
CREATE UNIQUE INDEX idx_night_items_name ON night_pharmacy_items(name COLLATE NOCASE);

-- One row per night (business_date = the evening the cycle started).
CREATE TABLE night_pharmacy_cycles (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  business_date TEXT NOT NULL,
  opened_at TEXT NOT NULL,
  opened_by INTEGER REFERENCES users(id),        -- null when the worker opened it
  opened_forced INTEGER NOT NULL DEFAULT 0,      -- admin opened outside the window
  closed_at TEXT,
  closed_by INTEGER REFERENCES users(id),
  closed_forced INTEGER NOT NULL DEFAULT 0,
  status TEXT NOT NULL DEFAULT 'open' CHECK (status IN ('open','closed','abandoned')),
  total_restock_paise INTEGER NOT NULL DEFAULT 0,
  total_dispensed_paise INTEGER NOT NULL DEFAULT 0,
  total_returned_paise INTEGER NOT NULL DEFAULT 0,
  total_discarded_paise INTEGER NOT NULL DEFAULT 0,
  notes TEXT
);
CREATE UNIQUE INDEX idx_night_cycle_open ON night_pharmacy_cycles(business_date) WHERE status = 'open';
CREATE UNIQUE INDEX idx_night_cycle_single_open ON night_pharmacy_cycles(status) WHERE status = 'open';
CREATE INDEX idx_night_cycle_date ON night_pharmacy_cycles(business_date);

-- Night batches. Each restock creates a row; closing returns or discards
-- whatever is left and zeroes qty_remaining.
CREATE TABLE night_pharmacy_stock (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  cycle_id INTEGER NOT NULL REFERENCES night_pharmacy_cycles(id),
  night_item_id INTEGER NOT NULL REFERENCES night_pharmacy_items(id),
  batch_no TEXT NOT NULL,
  expiry_on TEXT NOT NULL,
  qty_received INTEGER NOT NULL CHECK (qty_received > 0),
  qty_remaining INTEGER NOT NULL CHECK (qty_remaining >= 0),
  source_pharmacy_item_id INTEGER REFERENCES pharmacy_items(id),
  received_at TEXT NOT NULL,
  returned_qty INTEGER NOT NULL DEFAULT 0 CHECK (returned_qty >= 0),
  discarded_qty INTEGER NOT NULL DEFAULT 0 CHECK (discarded_qty >= 0),
  UNIQUE (night_item_id, batch_no, received_at)
);
CREATE INDEX idx_night_stock_item ON night_pharmacy_stock(night_item_id);
CREATE INDEX idx_night_stock_remaining ON night_pharmacy_stock(qty_remaining);
CREATE INDEX idx_night_stock_cycle ON night_pharmacy_stock(cycle_id);

-- Every unit in or out. qty is always positive; kind says the direction.
CREATE TABLE night_pharmacy_movements (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  cycle_id INTEGER NOT NULL REFERENCES night_pharmacy_cycles(id),
  night_item_id INTEGER NOT NULL REFERENCES night_pharmacy_items(id),
  night_stock_id INTEGER REFERENCES night_pharmacy_stock(id),
  kind TEXT NOT NULL CHECK (kind IN ('restock','dispense','return','discard')),
  qty INTEGER NOT NULL CHECK (qty > 0),
  unit_price_paise INTEGER NOT NULL DEFAULT 0,
  total_paise INTEGER NOT NULL DEFAULT 0,
  visit_id INTEGER REFERENCES visits(id),
  visit_charge_id INTEGER REFERENCES visit_charges(id),
  income_id INTEGER REFERENCES incomes(id),
  patient_name TEXT,
  payment_method TEXT,
  pharmacy_movement_id INTEGER REFERENCES pharmacy_movements(id),
  notes TEXT,
  created_at TEXT NOT NULL,
  created_by INTEGER REFERENCES users(id)
);
CREATE INDEX idx_night_moves_cycle ON night_pharmacy_movements(cycle_id);
CREATE INDEX idx_night_moves_stock ON night_pharmacy_movements(night_stock_id);

INSERT OR IGNORE INTO settings (key, value) VALUES
  ('night_pharmacy.open_time', '23:00'),
  ('night_pharmacy.close_time', '08:00'),
  ('night_pharmacy.auto_open_enabled', 'true'),
  ('night_pharmacy.auto_close_enabled', 'true');
