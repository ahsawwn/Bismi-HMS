-- Auth, queue, consultation, print-readiness and IPD schema.
-- This file is appended after 005_currency_pkr.sql in MIGRATIONS, so it is
-- applied as user_version 7. The 005 filename is retained from the requested
-- artifact name; migration order, not filename, is authoritative.

-- ===== AUTH =====
-- The original users table (003_users.sql) is rebuilt to add the six-role
-- matrix, linked clinical staff rows and persisted-session support. Password
-- hashes, usernames and login history are preserved verbatim.
CREATE TABLE users_new (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  username TEXT NOT NULL UNIQUE COLLATE NOCASE,
  password_hash TEXT NOT NULL,
  role TEXT NOT NULL CHECK (role IN
    ('admin', 'reception', 'doctor', 'lab', 'pharmacy', 'accountant')),
  display_name TEXT NOT NULL,
  staff_id INTEGER REFERENCES staff(id),
  doctor_id INTEGER REFERENCES doctors(id),
  active INTEGER NOT NULL DEFAULT 1,
  must_change_password INTEGER NOT NULL DEFAULT 0,
  created_at TEXT NOT NULL DEFAULT (datetime('now')),
  last_login_at TEXT
);

INSERT INTO users_new (
  id, username, password_hash, role, display_name,
  active, must_change_password, created_at, last_login_at
)
SELECT
  id,
  username,
  password_hash,
  CASE role
    WHEN 'manager' THEN 'reception'
    WHEN 'cashier' THEN 'reception'
    ELSE role
  END,
  full_name,
  active,
  must_change_password,
  created_at,
  last_login_at
FROM users;

DROP TABLE users;
ALTER TABLE users_new RENAME TO users;
CREATE INDEX idx_users_role ON users(role);
CREATE INDEX idx_users_active ON users(active);

-- Sessions are persisted in SQLite. Tauri keeps the active token in
-- tauri-plugin-store; web clients keep it in localStorage. A session expires
-- after 12 hours of inactivity and is hard-capped at 7 days from creation.
CREATE TABLE sessions (
  token TEXT PRIMARY KEY,
  user_id INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  created_at TEXT NOT NULL DEFAULT (datetime('now')),
  expires_at TEXT NOT NULL,
  last_seen_at TEXT NOT NULL DEFAULT (datetime('now'))
);
CREATE INDEX idx_sessions_user ON sessions(user_id);
CREATE INDEX idx_sessions_expires ON sessions(expires_at);

-- ===== PATIENT CNIC =====
-- Legacy NULL CNICs remain valid. Walk-ins use a reason instead of a CNIC.
ALTER TABLE patients ADD COLUMN cnic TEXT;
ALTER TABLE patients ADD COLUMN cnic_reason TEXT;
CREATE UNIQUE INDEX idx_patients_cnic ON patients(cnic) WHERE cnic IS NOT NULL;
CREATE INDEX idx_patients_cnic_lookup ON patients(cnic);

-- ===== TOKEN QUEUE =====
-- One sequence per business date, never per doctor, never reused after a
-- cancel/skip. Prefix 'T-' is applied at the service layer.
CREATE TABLE visit_tokens (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  visit_id INTEGER NOT NULL REFERENCES visits(id) ON DELETE CASCADE,
  doctor_id INTEGER NOT NULL REFERENCES doctors(id),
  token_number INTEGER NOT NULL,
  business_date TEXT NOT NULL,
  status TEXT NOT NULL DEFAULT 'waiting'
    CHECK (status IN ('waiting', 'in_consult', 'done', 'skipped', 'cancelled')),
  called_at TEXT,
  completed_at TEXT,
  created_at TEXT NOT NULL DEFAULT (datetime('now')),
  UNIQUE (business_date, token_number)
);
CREATE INDEX idx_visit_tokens_day_doctor ON visit_tokens(business_date, doctor_id, status);
CREATE INDEX idx_visit_tokens_status ON visit_tokens(status);
CREATE INDEX idx_visit_tokens_business_date ON visit_tokens(business_date);

-- ===== CONSULTATIONS =====
CREATE TABLE consultations (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  visit_id INTEGER NOT NULL REFERENCES visits(id) ON DELETE CASCADE,
  doctor_id INTEGER NOT NULL REFERENCES doctors(id),
  diagnosis TEXT,
  chief_complaints TEXT,
  examination_notes TEXT,
  advice TEXT,
  follow_up_on TEXT,
  completed_at TEXT,
  created_at TEXT NOT NULL DEFAULT (datetime('now'))
);
CREATE INDEX idx_consultations_visit ON consultations(visit_id);
CREATE INDEX idx_consultations_doctor ON consultations(doctor_id);

-- ===== SOFT VOIDING =====
-- Lab refusals and cancelled charges are never deleted; they are voided in the
-- same transaction and remain visible in the audit trail.
ALTER TABLE visit_charges ADD COLUMN voided_at TEXT;
ALTER TABLE visit_charges ADD COLUMN voided_reason TEXT;
CREATE INDEX idx_visit_charges_voided ON visit_charges(voided_at);

ALTER TABLE lab_order_items ADD COLUMN refused_at TEXT;
ALTER TABLE lab_order_items ADD COLUMN refused_reason TEXT;

-- ===== SERVER / QUEUE SETTINGS =====
INSERT OR IGNORE INTO settings (key, value) VALUES
  ('server.port', '3777'),
  ('server.enabled', 'true'),
  ('queue.display_message', 'Welcome to Bismi Complex Hospital'),
  ('queue.show_full_name', 'false');

-- ===== BEDS / IPD =====
ALTER TABLE visits ADD COLUMN visit_type TEXT NOT NULL DEFAULT 'opd';

CREATE TABLE wards (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  name TEXT NOT NULL,
  ward_type TEXT NOT NULL CHECK (ward_type IN
    ('general', 'private', 'semi_private', 'icu', 'emergency', 'maternity', 'pediatric')),
  floor TEXT,
  notes TEXT,
  active INTEGER NOT NULL DEFAULT 1,
  created_at TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE TABLE beds (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  ward_id INTEGER NOT NULL REFERENCES wards(id),
  bed_number TEXT NOT NULL,
  status TEXT NOT NULL DEFAULT 'available'
    CHECK (status IN ('available', 'occupied', 'maintenance')),
  daily_rate_paise INTEGER NOT NULL DEFAULT 0,
  notes TEXT,
  UNIQUE (ward_id, bed_number)
);
CREATE INDEX idx_beds_ward ON beds(ward_id);
CREATE INDEX idx_beds_status ON beds(status);

CREATE TABLE admissions (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  patient_id INTEGER NOT NULL REFERENCES patients(id),
  bed_id INTEGER NOT NULL REFERENCES beds(id),
  doctor_id INTEGER REFERENCES doctors(id),
  visit_id INTEGER REFERENCES visits(id),
  admitted_on TEXT NOT NULL DEFAULT (datetime('now')),
  discharged_on TEXT,
  status TEXT NOT NULL DEFAULT 'admitted'
    CHECK (status IN ('admitted', 'discharged', 'transferred')),
  daily_rate_paise INTEGER NOT NULL DEFAULT 0,
  notes TEXT,
  created_at TEXT NOT NULL DEFAULT (datetime('now'))
);
CREATE INDEX idx_admissions_patient ON admissions(patient_id);
CREATE INDEX idx_admissions_status ON admissions(status);
CREATE INDEX idx_admissions_bed ON admissions(bed_id);

CREATE TABLE bed_transfers (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  admission_id INTEGER NOT NULL REFERENCES admissions(id),
  from_bed_id INTEGER NOT NULL REFERENCES beds(id),
  to_bed_id INTEGER NOT NULL REFERENCES beds(id),
  transferred_at TEXT NOT NULL DEFAULT (datetime('now')),
  reason TEXT,
  performed_by TEXT
);
