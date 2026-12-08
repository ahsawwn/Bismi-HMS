-- Additive permissions layer. Roles (capability groups in role_permissions)
-- stay exactly as they are; a wired action must pass the role check AND the
-- permission check. A user has a permission when they are admin (implicit, in
-- code), hold a user grant, or their role profile holds it by default.
CREATE TABLE permissions (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  name TEXT NOT NULL UNIQUE,
  display_name TEXT NOT NULL,
  description TEXT,
  category TEXT NOT NULL,
  sensitive INTEGER NOT NULL DEFAULT 0 CHECK (sensitive IN (0, 1)),
  created_at TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE TABLE user_permissions (
  user_id INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  permission_id INTEGER NOT NULL REFERENCES permissions(id) ON DELETE CASCADE,
  granted_by INTEGER NOT NULL REFERENCES users(id),
  granted_at TEXT NOT NULL DEFAULT (datetime('now')),
  notes TEXT,
  PRIMARY KEY (user_id, permission_id)
);
CREATE INDEX idx_user_perms_user ON user_permissions(user_id);

-- Keyed by role profile (users.role), the same safety profile the
-- capability ceilings use.
CREATE TABLE role_default_permissions (
  role TEXT NOT NULL CHECK (role IN ('admin','reception','doctor','lab','pharmacy','accountant','nurse','cleaner')),
  permission_id INTEGER NOT NULL REFERENCES permissions(id) ON DELETE CASCADE,
  PRIMARY KEY (role, permission_id)
);

-- Append-only. A row names either one user (user grant) or one role (role
-- default), never both.
CREATE TABLE permission_audit (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  user_id INTEGER REFERENCES users(id),
  role TEXT,
  permission_id INTEGER NOT NULL REFERENCES permissions(id),
  action TEXT NOT NULL CHECK (action IN ('granted','revoked')),
  actor_id INTEGER NOT NULL REFERENCES users(id),
  notes TEXT,
  created_at TEXT NOT NULL DEFAULT (datetime('now')),
  CHECK ((user_id IS NULL) <> (role IS NULL))
);
CREATE INDEX idx_perm_audit_user ON permission_audit(user_id, created_at DESC);
CREATE INDEX idx_perm_audit_created ON permission_audit(created_at DESC);

CREATE TRIGGER permission_audit_no_update BEFORE UPDATE ON permission_audit
BEGIN SELECT RAISE(ABORT, 'permission_audit is append-only'); END;
CREATE TRIGGER permission_audit_no_delete BEFORE DELETE ON permission_audit
BEGIN SELECT RAISE(ABORT, 'permission_audit is append-only'); END;

INSERT INTO permissions (name, display_name, category, sensitive) VALUES
('view_patients', 'View patient records', 'patients', 0),
('edit_patients', 'Edit patient records', 'patients', 0),
('delete_patients', 'Delete patient records', 'patients', 1),
('view_patient_billing', 'View patient billing', 'patients', 0),
('view_all_patients', 'View all patients (not just assigned)', 'patients', 0),
('record_payment', 'Record payments', 'billing', 0),
('void_charge', 'Void a charge', 'billing', 1),
('reverse_payment', 'Reverse a payment', 'billing', 1),
('view_reports_financial', 'View financial reports', 'billing', 1),
('close_shift', 'Close shift', 'billing', 0),
('finalize_day', 'Finalize day book', 'billing', 1),
('view_lab_orders', 'View lab orders', 'lab', 0),
('enter_lab_results', 'Enter lab results', 'lab', 0),
('approve_print_lab', 'Approve lab report printing', 'lab', 0),
('manage_lab_tests', 'Manage lab tests and profiles', 'lab', 1),
('manage_reference_ranges', 'Manage reference ranges', 'lab', 1),
('view_pharmacy', 'View pharmacy inventory', 'pharmacy', 0),
('dispense_pharmacy', 'Dispense from pharmacy', 'pharmacy', 0),
('manage_pharmacy_items', 'Manage pharmacy inventory', 'pharmacy', 1),
('manage_night_pharmacy', 'Manage night pharmacy', 'pharmacy', 0),
('consume_trolley', 'Consume from emergency trolley', 'pharmacy', 0),
('manage_trolley', 'Manage trolley inventory', 'pharmacy', 1),
('view_consultations', 'View consultations', 'clinical', 0),
('write_prescriptions', 'Write prescriptions', 'clinical', 0),
('view_iv_orders', 'View IV orders', 'clinical', 0),
('manage_iv_orders', 'Create/manage IV orders', 'clinical', 0),
('view_surgeries', 'View surgeries', 'clinical', 0),
('manage_surgeries', 'Schedule and complete surgeries', 'clinical', 1),
('view_pregnancies', 'View pregnancy records', 'clinical', 0),
('manage_pregnancies', 'Create/edit pregnancy records', 'clinical', 0),
('view_ultrasounds', 'View ultrasound reports', 'clinical', 0),
('manage_ultrasounds', 'Create/sign ultrasound reports', 'clinical', 0),
('view_bloodbank', 'View blood bank inventory', 'bloodbank', 0),
('receive_blood_units', 'Receive blood units', 'bloodbank', 0),
('cross_match', 'Cross-match blood units', 'bloodbank', 1),
('issue_blood', 'Issue blood units', 'bloodbank', 1),
('verify_crossmatch', 'Verify cross-match (senior)', 'bloodbank', 1),
('view_staff', 'View staff records', 'staff', 0),
('manage_staff', 'Manage staff records', 'staff', 1),
('view_payroll', 'View payroll', 'staff', 1),
('manage_payroll', 'Manage payroll', 'staff', 1),
('view_roster', 'View duty roster', 'staff', 0),
('manage_roster', 'Manage duty roster', 'staff', 0),
('view_attendance', 'View attendance records', 'staff', 0),
('manage_attendance', 'Manage attendance', 'staff', 1),
('create_tasks', 'Create tasks for other staff', 'staff', 0),
('view_all_tasks', 'View all tasks', 'staff', 0),
('use_chat', 'Use staff chat', 'chat', 0),
('create_groups', 'Create chat groups', 'chat', 0),
('view_settings', 'View settings', 'admin', 0),
('manage_settings', 'Change settings', 'admin', 1),
('manage_users', 'Create/manage user accounts', 'admin', 1),
('manage_permissions', 'Manage user permissions', 'admin', 1),
('view_audit_log', 'View audit log', 'admin', 1),
('backup_restore', 'Backup and restore database', 'admin', 1),
('view_server_config', 'View server and LAN config', 'admin', 0),
('view_reports_clinical', 'View clinical reports', 'reports', 0),
('view_reports_operational', 'View operational reports', 'reports', 0),
('export_data', 'Export data (CSV/PDF)', 'reports', 1);

-- Role defaults = today's behaviour. Every permission wired to a command is
-- held by every profile whose capability ceiling reaches that command
-- (checked by permission_service tests), so nothing changes on upgrade.
-- Reception voids and reverses (DESK_ROLES) and lab verifies cross-matches
-- (LAB_ROLES) today, so those three are included below.
INSERT INTO role_default_permissions (role, permission_id)
SELECT 'reception', id FROM permissions WHERE name IN (
  'view_patients', 'edit_patients', 'view_patient_billing', 'record_payment',
  'void_charge', 'reverse_payment',
  'close_shift', 'view_lab_orders', 'view_pharmacy', 'view_consultations',
  'view_iv_orders', 'view_bloodbank', 'view_staff', 'create_tasks',
  'use_chat', 'view_reports_operational', 'view_attendance'
);

INSERT INTO role_default_permissions (role, permission_id)
SELECT 'doctor', id FROM permissions WHERE name IN (
  'view_patients', 'edit_patients', 'view_patient_billing', 'view_lab_orders',
  'view_consultations', 'write_prescriptions', 'view_iv_orders', 'manage_iv_orders',
  'view_surgeries', 'manage_surgeries', 'view_pregnancies', 'manage_pregnancies',
  'view_ultrasounds', 'manage_ultrasounds', 'view_bloodbank', 'cross_match',
  'view_staff', 'view_roster', 'view_attendance', 'create_tasks',
  'use_chat', 'view_reports_clinical'
);

INSERT INTO role_default_permissions (role, permission_id)
SELECT 'lab', id FROM permissions WHERE name IN (
  'view_patients', 'view_lab_orders', 'enter_lab_results', 'approve_print_lab',
  'view_bloodbank', 'receive_blood_units', 'cross_match', 'issue_blood',
  'verify_crossmatch',
  'use_chat', 'view_reports_clinical'
);

INSERT INTO role_default_permissions (role, permission_id)
SELECT 'pharmacy', id FROM permissions WHERE name IN (
  'view_patients', 'view_pharmacy', 'dispense_pharmacy', 'manage_pharmacy_items',
  'manage_night_pharmacy', 'consume_trolley', 'view_consultations',
  'use_chat', 'view_reports_operational'
);

INSERT INTO role_default_permissions (role, permission_id)
SELECT 'nurse', id FROM permissions WHERE name IN (
  'view_patients', 'view_consultations', 'view_iv_orders', 'manage_iv_orders',
  'view_surgeries', 'view_pregnancies', 'view_ultrasounds', 'view_bloodbank',
  'use_chat', 'view_roster', 'view_attendance'
);

INSERT INTO role_default_permissions (role, permission_id)
SELECT 'cleaner', id FROM permissions WHERE name IN ('use_chat');

INSERT INTO role_default_permissions (role, permission_id)
SELECT 'accountant', id FROM permissions WHERE name IN (
  'view_patient_billing', 'view_reports_financial', 'finalize_day',
  'view_payroll', 'manage_payroll', 'view_attendance',
  'use_chat', 'view_reports_operational', 'export_data'
);

INSERT INTO role_default_permissions (role, permission_id)
SELECT 'admin', id FROM permissions;
