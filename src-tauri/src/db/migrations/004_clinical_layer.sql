-- Patient master
CREATE TABLE patients (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  name TEXT NOT NULL,
  phone TEXT,
  alt_phone TEXT,
  gender TEXT CHECK (gender IN ('male','female','other') OR gender IS NULL),
  date_of_birth TEXT,                       -- ISO date, nullable
  age_years INTEGER,                        -- kept for adults with no DOB
  address TEXT,
  blood_group TEXT,
  allergies TEXT,
  chronic_conditions TEXT,
  notes TEXT,
  created_at TEXT NOT NULL DEFAULT (datetime('now')),
  updated_at TEXT NOT NULL DEFAULT (datetime('now'))
);
CREATE INDEX idx_patients_phone ON patients(phone);
CREATE INDEX idx_patients_name ON patients(name);

-- Link visits to patients + invoice numbers
ALTER TABLE visits ADD COLUMN patient_id INTEGER REFERENCES patients(id);
ALTER TABLE visits ADD COLUMN invoice_number TEXT;
ALTER TABLE visits ADD COLUMN invoice_generated_at TEXT;
CREATE UNIQUE INDEX idx_visits_invoice ON visits(invoice_number) WHERE invoice_number IS NOT NULL;

-- Prescriptions
CREATE TABLE prescriptions (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  visit_id INTEGER NOT NULL REFERENCES visits(id) ON DELETE CASCADE,
  doctor_id INTEGER REFERENCES doctors(id),
  complaints TEXT,
  diagnosis TEXT,
  advice TEXT,
  follow_up_on TEXT,
  created_at TEXT NOT NULL DEFAULT (datetime('now'))
);
CREATE INDEX idx_prescriptions_visit ON prescriptions(visit_id);

CREATE TABLE prescription_items (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  prescription_id INTEGER NOT NULL REFERENCES prescriptions(id) ON DELETE CASCADE,
  medicine_name TEXT NOT NULL,
  dosage TEXT,                              -- e.g. '1-0-1'
  frequency TEXT,                           -- e.g. 'after meals, twice daily'
  duration_days INTEGER,
  instructions TEXT,
  sort_order INTEGER NOT NULL DEFAULT 0
);
CREATE INDEX idx_presc_items_presc ON prescription_items(prescription_id);

-- Lab catalog + orders + results
CREATE TABLE lab_tests (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  name TEXT NOT NULL,
  category TEXT,                            -- e.g. 'hematology','biochemistry','radiology'
  sample_type TEXT,                         -- e.g. 'blood','urine','x-ray'
  price_paise INTEGER NOT NULL DEFAULT 0,
  reference_range TEXT,
  unit TEXT,
  active INTEGER NOT NULL DEFAULT 1,
  created_at TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE TABLE lab_orders (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  visit_id INTEGER NOT NULL REFERENCES visits(id) ON DELETE CASCADE,
  status TEXT NOT NULL DEFAULT 'ordered' CHECK (status IN ('ordered','in_progress','completed','cancelled')),
  ordered_at TEXT NOT NULL DEFAULT (datetime('now')),
  completed_at TEXT,
  notes TEXT
);
CREATE INDEX idx_lab_orders_visit ON lab_orders(visit_id);
CREATE INDEX idx_lab_orders_status ON lab_orders(status);

CREATE TABLE lab_order_items (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  lab_order_id INTEGER NOT NULL REFERENCES lab_orders(id) ON DELETE CASCADE,
  lab_test_id INTEGER NOT NULL REFERENCES lab_tests(id),
  result_value TEXT,
  result_notes TEXT,
  completed_at TEXT
);
CREATE INDEX idx_lab_items_order ON lab_order_items(lab_order_id);

-- Pharmacy
CREATE TABLE pharmacy_items (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  name TEXT NOT NULL,
  form TEXT,                                -- tablet, syrup, injection, etc.
  strength TEXT,                            -- e.g. '500 mg'
  unit TEXT NOT NULL DEFAULT 'pcs',
  stock_qty INTEGER NOT NULL DEFAULT 0,
  reorder_level INTEGER NOT NULL DEFAULT 10,
  purchase_price_paise INTEGER NOT NULL DEFAULT 0,
  sale_price_paise INTEGER NOT NULL DEFAULT 0,
  batch_no TEXT,
  expiry_on TEXT,
  active INTEGER NOT NULL DEFAULT 1,
  created_at TEXT NOT NULL DEFAULT (datetime('now'))
);
CREATE INDEX idx_pharmacy_active ON pharmacy_items(active);
CREATE INDEX idx_pharmacy_low_stock ON pharmacy_items(stock_qty, reorder_level);

CREATE TABLE pharmacy_movements (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  item_id INTEGER NOT NULL REFERENCES pharmacy_items(id),
  kind TEXT NOT NULL CHECK (kind IN ('purchase','sale','adjustment','return')),
  qty_change INTEGER NOT NULL,              -- +purchase/return, -sale, +/-adjustment
  unit_price_paise INTEGER NOT NULL DEFAULT 0,
  total_paise INTEGER NOT NULL DEFAULT 0,
  visit_id INTEGER REFERENCES visits(id),
  supplier TEXT,
  reason TEXT,
  created_at TEXT NOT NULL DEFAULT (datetime('now'))
);
CREATE INDEX idx_pharmacy_movements_item ON pharmacy_movements(item_id);
CREATE INDEX idx_pharmacy_movements_created ON pharmacy_movements(created_at);

-- Settings (key-value, typed via Zod in the app)
CREATE TABLE settings (
  key TEXT PRIMARY KEY,
  value TEXT NOT NULL,
  updated_at TEXT NOT NULL DEFAULT (datetime('now'))
);

INSERT INTO settings (key, value) VALUES
  ('hospital.name', 'Bismi Complex Hospital'),
  ('hospital.address', ''),
  ('hospital.phone', ''),
  ('hospital.reg_no', ''),
  ('hospital.gst_no', ''),
  ('hospital.logo_path', ''),
  ('invoice.prefix', 'BCH'),
  ('currency', 'INR');

-- Audit log
CREATE TABLE audit_log (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  event_type TEXT NOT NULL,                 -- 'shift.open', 'day.finalize', 'invoice.issue', 'backup.create', etc.
  entity TEXT NOT NULL,                     -- 'shift', 'daily_record', 'visit', 'settings', etc.
  entity_id TEXT,
  summary TEXT NOT NULL,
  actor TEXT,
  created_at TEXT NOT NULL DEFAULT (datetime('now'))
);
CREATE INDEX idx_audit_created ON audit_log(created_at);
CREATE INDEX idx_audit_entity ON audit_log(entity, entity_id);

-- Backfill: create patients from existing visits, link them.
-- Phone is authoritative when present; name-only visits get their own patient.
INSERT INTO patients (name, phone, gender, age_years, created_at)
SELECT DISTINCT v.patient_name, v.patient_phone, v.patient_gender, v.patient_age, MIN(v.created_at)
FROM visits v
WHERE v.patient_phone IS NOT NULL AND v.patient_phone != ''
GROUP BY v.patient_phone, v.patient_name, v.patient_gender, v.patient_age;

UPDATE visits
SET patient_id = (SELECT p.id FROM patients p WHERE p.phone = visits.patient_phone LIMIT 1)
WHERE patient_phone IS NOT NULL AND patient_phone != '';

-- Visits without phone: create one patient per (name, gender, age) tuple.
INSERT INTO patients (name, gender, age_years, created_at)
SELECT v.patient_name, v.patient_gender, v.patient_age, MIN(v.created_at)
FROM visits v
WHERE v.patient_id IS NULL
GROUP BY v.patient_name, v.patient_gender, v.patient_age;

UPDATE visits
SET patient_id = (
  SELECT p.id FROM patients p
  WHERE p.phone IS NULL
    AND p.name = visits.patient_name
    AND COALESCE(p.age_years,-1) = COALESCE(visits.patient_age,-1)
  LIMIT 1
)
WHERE patient_id IS NULL;
