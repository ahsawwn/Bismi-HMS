-- Migration 051: vial collection (barcoded tubes per visit) and external lab dispatch.
-- A tube is drawn once per visit and serves every test that needs that tube type.
-- Referral (IDC) tubes leave in an external_lab_dispatches batch; what the hospital
-- pays the external lab is recorded later by the desk as an expense (money stays
-- with the desk: the lab never records cost).

CREATE TABLE visit_vials (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  visit_id INTEGER NOT NULL REFERENCES visits(id),
  vial_type_id INTEGER NOT NULL REFERENCES vial_types(id),
  barcode TEXT NOT NULL UNIQUE,
  volume_ml REAL,
  collected_at TEXT NOT NULL DEFAULT (datetime('now')),   -- UTC
  collected_by INTEGER NOT NULL REFERENCES users(id),
  status TEXT NOT NULL DEFAULT 'collected'
    CHECK (status IN ('collected','dispatched_external','received_lab','rejected')),
  rejection_reason TEXT,
  notes TEXT,
  CHECK (status <> 'rejected' OR rejection_reason IS NOT NULL)
);
CREATE INDEX idx_visit_vials_visit ON visit_vials(visit_id);

-- Which ordered tests a tube serves.
CREATE TABLE test_vial_assignments (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  lab_order_item_id INTEGER NOT NULL REFERENCES lab_order_items(id) ON DELETE CASCADE,
  visit_vial_id INTEGER NOT NULL REFERENCES visit_vials(id) ON DELETE CASCADE,
  UNIQUE (lab_order_item_id, visit_vial_id)
);
CREATE INDEX idx_tva_vial ON test_vial_assignments(visit_vial_id);

-- A batch of referral tubes handed to the external lab's rider.
CREATE TABLE external_lab_dispatches (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  lab_name TEXT NOT NULL,
  status TEXT NOT NULL DEFAULT 'dispatched'
    CHECK (status IN ('dispatched','received','cancelled')),
  dispatched_at TEXT NOT NULL DEFAULT (datetime('now')),  -- UTC
  dispatched_by INTEGER NOT NULL REFERENCES users(id),
  notes TEXT,
  received_at TEXT,
  received_by INTEGER REFERENCES users(id),
  receipt_number TEXT,
  cost_paise INTEGER CHECK (cost_paise IS NULL OR cost_paise >= 0),
  paid_by INTEGER REFERENCES users(id),
  expense_id INTEGER REFERENCES expenses(id),
  CHECK (expense_id IS NULL OR cost_paise IS NOT NULL)
);
CREATE INDEX idx_ext_dispatch_status ON external_lab_dispatches(status, dispatched_at);

-- A tube travels in at most one dispatch.
CREATE TABLE external_dispatch_vials (
  dispatch_id INTEGER NOT NULL REFERENCES external_lab_dispatches(id) ON DELETE CASCADE,
  visit_vial_id INTEGER NOT NULL UNIQUE REFERENCES visit_vials(id),
  PRIMARY KEY (dispatch_id, visit_vial_id)
);

INSERT INTO settings (key, value) VALUES
  ('lab.vial_barcode_required', 'true')
ON CONFLICT(key) DO NOTHING;
