-- Nurse role (phone-only, ward-scoped): vitals, append-only nursing notes and
-- IV running/completed status. Applied as user_version 38.

-- ===== ROLES =====
-- roles.profile and role_permissions.permission are CHECK lists, so both
-- tables are rebuilt. The runner keeps foreign keys off during migrations, so
-- users.role → roles(code) survives the swap and is verified afterwards.
CREATE TABLE roles_new (
  code TEXT PRIMARY KEY,
  label TEXT NOT NULL,
  profile TEXT NOT NULL CHECK (profile IN
    ('admin', 'reception', 'doctor', 'lab', 'pharmacy', 'accountant', 'nurse')),
  active INTEGER NOT NULL DEFAULT 1 CHECK (active IN (0, 1)),
  system INTEGER NOT NULL DEFAULT 0 CHECK (system IN (0, 1)),
  sort_order INTEGER NOT NULL DEFAULT 0 CHECK (sort_order BETWEEN 0 AND 10000)
);
INSERT INTO roles_new (code, label, profile, active, system, sort_order)
  SELECT code, label, profile, active, system, sort_order FROM roles;

CREATE TABLE role_permissions_new (
  role_code TEXT NOT NULL REFERENCES roles(code) ON DELETE CASCADE,
  permission TEXT NOT NULL CHECK (permission IN
    ('authenticated', 'admin', 'desk', 'finance', 'clinical_read', 'prescriber',
     'lab', 'lab_read', 'pharmacy', 'queue', 'consult', 'duty', 'doctor_read',
     'print_request', 'nursing')),
  PRIMARY KEY (role_code, permission)
);
INSERT INTO role_permissions_new (role_code, permission)
  SELECT role_code, permission FROM role_permissions;

DROP TABLE role_permissions;
DROP TABLE roles;
ALTER TABLE roles_new RENAME TO roles;
ALTER TABLE role_permissions_new RENAME TO role_permissions;
CREATE INDEX idx_roles_active ON roles(active);
CREATE INDEX idx_roles_profile ON roles(profile);
CREATE INDEX idx_role_permissions_permission ON role_permissions(permission);

INSERT OR IGNORE INTO roles (code, label, profile, system, sort_order)
  VALUES ('nurse', 'Nurse', 'nurse', 1, 6);
INSERT OR IGNORE INTO role_permissions (role_code, permission) VALUES
  ('nurse', 'authenticated'), ('nurse', 'nursing'),
  ('admin', 'nursing');

-- ===== WARD ASSIGNMENT =====
-- A nurse login reaches its ward through users.staff_id → staff.assigned_ward_id.
ALTER TABLE staff ADD COLUMN assigned_ward_id INTEGER REFERENCES wards(id);

-- ===== VITALS =====
CREATE TABLE patient_vitals (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  admission_id INTEGER NOT NULL REFERENCES admissions(id),
  recorded_at TEXT NOT NULL DEFAULT (datetime('now')),
  recorded_by INTEGER NOT NULL REFERENCES users(id),
  temperature_c REAL,
  pulse_bpm INTEGER,
  bp_systolic INTEGER,
  bp_diastolic INTEGER,
  spo2 INTEGER,
  respiratory_rate INTEGER,
  blood_sugar_mgdl INTEGER,
  weight_kg REAL,
  pain_score INTEGER CHECK (pain_score BETWEEN 0 AND 10),
  notes TEXT,
  created_at TEXT NOT NULL DEFAULT (datetime('now'))
);
CREATE INDEX idx_patient_vitals_admission ON patient_vitals(admission_id, recorded_at);

-- ===== NURSING NOTES (append-only) =====
CREATE TABLE admission_notes (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  admission_id INTEGER NOT NULL REFERENCES admissions(id),
  note TEXT NOT NULL,
  created_at TEXT NOT NULL DEFAULT (datetime('now')),
  created_by INTEGER NOT NULL REFERENCES users(id)
);
CREATE INDEX idx_admission_notes_admission ON admission_notes(admission_id, id);

CREATE TRIGGER admission_notes_no_update BEFORE UPDATE ON admission_notes
BEGIN
  SELECT RAISE(ABORT, 'admission notes are append-only');
END;
CREATE TRIGGER admission_notes_no_delete BEFORE DELETE ON admission_notes
BEGIN
  SELECT RAISE(ABORT, 'admission notes are append-only');
END;

-- ===== IV STATUS =====
-- ordered → running → completed, set by the ward nurse. 'cancelled' is
-- reserved for prescribers; nurses can never set it.
ALTER TABLE iv_recordings ADD COLUMN status TEXT NOT NULL DEFAULT 'ordered'
  CHECK (status IN ('ordered', 'running', 'completed', 'cancelled'));
ALTER TABLE iv_recordings ADD COLUMN status_updated_at TEXT;
ALTER TABLE iv_recordings ADD COLUMN status_updated_by TEXT;
