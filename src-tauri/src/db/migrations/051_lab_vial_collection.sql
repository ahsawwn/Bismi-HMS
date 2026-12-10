-- Migration 051: Vial collection and external dispatch
-- Physical vial tracking with barcodes, and external lab dispatch with expense tracking

-- Create visit_vials table: physical tubes collected per visit
CREATE TABLE visit_vials (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  visit_id INTEGER NOT NULL REFERENCES visits(id),
  vial_type_id INTEGER NOT NULL REFERENCES vial_types(id),
  barcode TEXT NOT NULL UNIQUE,
  volume_ml REAL NOT NULL,
  collected_at TEXT NOT NULL DEFAULT (datetime('now')),
  collected_by INTEGER NOT NULL REFERENCES users(id),
  status TEXT NOT NULL DEFAULT 'collected'
    CHECK (status IN ('collected','dispatched_external','received_lab','used','rejected','returned')),
  rejection_reason TEXT,
  notes TEXT
);
CREATE INDEX idx_visit_vials_visit ON visit_vials(visit_id);
CREATE INDEX idx_visit_vials_barcode ON visit_vials(barcode);

-- Create test_vial_assignments: link test order items to collected vials
CREATE TABLE test_vial_assignments (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  lab_order_item_id INTEGER NOT NULL REFERENCES lab_order_items(id) ON DELETE CASCADE,
  visit_vial_id INTEGER NOT NULL REFERENCES visit_vials(id) ON DELETE CASCADE,
  UNIQUE (lab_order_item_id, visit_vial_id)
);
CREATE INDEX idx_tva_item ON test_vial_assignments(lab_order_item_id);
CREATE INDEX idx_tva_vial ON test_vial_assignments(visit_vial_id);

-- Extend external_lab_dispatches with cost and receipt tracking
-- receipt_number already exists from earlier prompt, but adding paid_by and expense_id
ALTER TABLE external_lab_dispatches ADD COLUMN paid_by INTEGER REFERENCES users(id);
ALTER TABLE external_lab_dispatches ADD COLUMN expense_id INTEGER REFERENCES expenses(id);

-- Settings for vial collection configuration
INSERT INTO settings (key, value) VALUES
  ('lab.vial_barcode_required', 'true'),   -- require barcode to save collection
  ('lab.barcode_scan_mode', 'both'),        -- 'typing' | 'scanning' | 'both'
  ('external.dispatch_requires_cost', 'true')
ON CONFLICT(key) DO NOTHING;