-- Editable roles with server-enforced capabilities.
-- The six built-in role codes become seed definitions with an immutable safety
-- profile. Users now reference roles(code), so custom roles can be assigned
-- without weakening the clinical billing redaction rules.

CREATE TABLE roles (
  code TEXT PRIMARY KEY,
  label TEXT NOT NULL,
  profile TEXT NOT NULL CHECK (profile IN
    ('admin', 'reception', 'doctor', 'lab', 'pharmacy', 'accountant')),
  active INTEGER NOT NULL DEFAULT 1 CHECK (active IN (0, 1)),
  system INTEGER NOT NULL DEFAULT 0 CHECK (system IN (0, 1)),
  sort_order INTEGER NOT NULL DEFAULT 0 CHECK (sort_order BETWEEN 0 AND 10000)
);

CREATE TABLE role_permissions (
  role_code TEXT NOT NULL REFERENCES roles(code) ON DELETE CASCADE,
  permission TEXT NOT NULL CHECK (permission IN
    ('authenticated', 'admin', 'desk', 'finance', 'clinical_read', 'prescriber',
     'lab', 'lab_read', 'pharmacy', 'queue', 'consult', 'duty', 'doctor_read',
     'print_request')),
  PRIMARY KEY (role_code, permission)
);

INSERT INTO roles (code, label, profile, system, sort_order) VALUES
  ('admin', 'Admin', 'admin', 1, 0),
  ('reception', 'Reception', 'reception', 1, 1),
  ('doctor', 'Doctor', 'doctor', 1, 2),
  ('lab', 'Lab', 'lab', 1, 3),
  ('pharmacy', 'Pharmacy', 'pharmacy', 1, 4),
  ('accountant', 'Accountant', 'accountant', 1, 5);

INSERT INTO role_permissions (role_code, permission) VALUES
  ('admin', 'authenticated'), ('admin', 'admin'), ('admin', 'desk'),
  ('admin', 'finance'), ('admin', 'clinical_read'), ('admin', 'prescriber'),
  ('admin', 'lab'), ('admin', 'lab_read'), ('admin', 'pharmacy'),
  ('admin', 'queue'), ('admin', 'consult'), ('admin', 'duty'),
  ('admin', 'doctor_read'), ('admin', 'print_request'),

  ('reception', 'authenticated'), ('reception', 'desk'), ('reception', 'finance'),
  ('reception', 'clinical_read'), ('reception', 'prescriber'),
  ('reception', 'lab_read'), ('reception', 'queue'), ('reception', 'print_request'),

  ('doctor', 'authenticated'), ('doctor', 'clinical_read'), ('doctor', 'prescriber'),
  ('doctor', 'lab_read'), ('doctor', 'queue'), ('doctor', 'consult'),
  ('doctor', 'duty'), ('doctor', 'doctor_read'), ('doctor', 'print_request'),

  ('lab', 'authenticated'), ('lab', 'lab'), ('lab', 'lab_read'),
  ('lab', 'print_request'),

  ('pharmacy', 'authenticated'), ('pharmacy', 'pharmacy'),

  ('accountant', 'authenticated'), ('accountant', 'finance');

CREATE INDEX idx_roles_active ON roles(active);
CREATE INDEX idx_roles_profile ON roles(profile);
CREATE INDEX idx_role_permissions_permission ON role_permissions(permission);

-- Rebuild users so role is a foreign key instead of a hardcoded CHECK list.
-- The migration runner disables foreign keys for rebuild migrations and checks
-- the schema before it commits.
CREATE TABLE users_new (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  username TEXT NOT NULL UNIQUE COLLATE NOCASE,
  password_hash TEXT NOT NULL,
  role TEXT NOT NULL REFERENCES roles(code),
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
  staff_id, doctor_id, active, must_change_password, created_at, last_login_at
)
SELECT
  id, username, password_hash, role, display_name,
  staff_id, doctor_id, active, must_change_password, created_at, last_login_at
FROM users;

DROP TABLE users;
ALTER TABLE users_new RENAME TO users;
CREATE INDEX idx_users_role ON users(role);
CREATE INDEX idx_users_active ON users(active);
