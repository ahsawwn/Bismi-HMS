-- Doctors catalog
CREATE TABLE doctors (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  name TEXT NOT NULL,
  specialty TEXT,
  default_fee_paise INTEGER NOT NULL DEFAULT 0,
  active INTEGER NOT NULL DEFAULT 1,
  created_at TEXT NOT NULL DEFAULT (datetime('now'))
);

-- Shifts (one open at a time, enforced in service layer)
CREATE TABLE shifts (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  shift_type TEXT NOT NULL CHECK (shift_type IN ('morning','evening','night')),
  business_date TEXT NOT NULL,               -- ISO date the shift belongs to
  opened_at TEXT NOT NULL DEFAULT (datetime('now')),
  opened_by TEXT,
  opening_cash_paise INTEGER NOT NULL DEFAULT 0,
  closed_at TEXT,                            -- NULL = still open
  closed_by TEXT,
  closing_cash_expected_paise INTEGER,
  closing_cash_actual_paise INTEGER,
  notes TEXT
);
CREATE UNIQUE INDEX idx_one_open_shift ON shifts((1)) WHERE closed_at IS NULL;
CREATE INDEX idx_shifts_date ON shifts(business_date);

-- Visits
CREATE TABLE visits (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  shift_id INTEGER NOT NULL REFERENCES shifts(id),
  patient_name TEXT NOT NULL,
  patient_phone TEXT,
  patient_age INTEGER,
  patient_gender TEXT CHECK (patient_gender IN ('male','female','other') OR patient_gender IS NULL),
  doctor_id INTEGER REFERENCES doctors(id),
  status TEXT NOT NULL DEFAULT 'open' CHECK (status IN ('open','completed','cancelled')),
  notes TEXT,
  created_at TEXT NOT NULL DEFAULT (datetime('now'))
);
CREATE INDEX idx_visits_shift ON visits(shift_id);
CREATE INDEX idx_visits_doctor ON visits(doctor_id);
CREATE INDEX idx_visits_created ON visits(created_at);

-- Charges (line items per visit)
CREATE TABLE visit_charges (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  visit_id INTEGER NOT NULL REFERENCES visits(id) ON DELETE CASCADE,
  category TEXT NOT NULL CHECK (category IN ('doctor_fee','lab','pharmacy','other')),
  description TEXT NOT NULL,
  amount_paise INTEGER NOT NULL CHECK (amount_paise >= 0),
  paid_method TEXT CHECK (paid_method IN ('cash','card','online','unpaid') OR paid_method IS NULL),
  created_at TEXT NOT NULL DEFAULT (datetime('now'))
);
CREATE INDEX idx_charges_visit ON visit_charges(visit_id);
CREATE INDEX idx_charges_category ON visit_charges(category);

-- Link existing expenses to shifts (nullable — old rows unaffected)
ALTER TABLE expenses ADD COLUMN shift_id INTEGER REFERENCES shifts(id);

-- A closed shift is an immutable financial record.
CREATE TRIGGER prevent_closed_shift_delete
BEFORE DELETE ON shifts
WHEN OLD.closed_at IS NOT NULL
BEGIN
  SELECT RAISE(ABORT, 'a closed shift cannot be deleted');
END;
