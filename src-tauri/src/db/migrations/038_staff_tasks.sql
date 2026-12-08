-- Staff tasks (broadcast to a user, role, group or everyone; first to accept
-- wins), staff groups, and the phone-only cleaner role. Applied as user_version 42.

-- ===== CLEANER ROLE =====
-- roles.profile is a CHECK list, so roles is rebuilt (12-step procedure; the
-- runner keeps foreign keys off, users.role and role_permissions.role_code
-- keep pointing at "roles" and are verified afterwards).
CREATE TABLE roles_new (
  code TEXT PRIMARY KEY,
  label TEXT NOT NULL,
  profile TEXT NOT NULL CHECK (profile IN
    ('admin', 'reception', 'doctor', 'lab', 'pharmacy', 'accountant', 'nurse', 'cleaner')),
  active INTEGER NOT NULL DEFAULT 1 CHECK (active IN (0, 1)),
  system INTEGER NOT NULL DEFAULT 0 CHECK (system IN (0, 1)),
  sort_order INTEGER NOT NULL DEFAULT 0 CHECK (sort_order BETWEEN 0 AND 10000)
);
INSERT INTO roles_new (code, label, profile, active, system, sort_order)
  SELECT code, label, profile, active, system, sort_order FROM roles;
DROP TABLE roles;
ALTER TABLE roles_new RENAME TO roles;
CREATE INDEX idx_roles_active ON roles(active);
CREATE INDEX idx_roles_profile ON roles(profile);

INSERT OR IGNORE INTO roles (code, label, profile, system, sort_order)
  VALUES ('cleaner', 'Cleaner', 'cleaner', 1, 7);
INSERT OR IGNORE INTO role_permissions (role_code, permission)
  VALUES ('cleaner', 'authenticated');

-- ===== STAFF GROUPS =====
CREATE TABLE staff_groups (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  name TEXT NOT NULL UNIQUE,
  description TEXT,
  group_type TEXT NOT NULL DEFAULT 'custom'
    CHECK (group_type IN ('role', 'ward', 'department', 'custom')),
  role TEXT,
  ward_id INTEGER REFERENCES wards(id),
  created_by INTEGER REFERENCES users(id),
  created_at TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE TABLE staff_group_members (
  group_id INTEGER NOT NULL REFERENCES staff_groups(id) ON DELETE CASCADE,
  user_id INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  joined_at TEXT NOT NULL DEFAULT (datetime('now')),
  PRIMARY KEY (group_id, user_id)
);

-- Role groups have no member rows: their members are the active users of
-- that role, resolved when a task is sent.
INSERT INTO staff_groups (name, group_type, role) VALUES
  ('All Nurses', 'role', 'nurse'),
  ('All Cleaners', 'role', 'cleaner'),
  ('All Lab Techs', 'role', 'lab'),
  ('All Receptionists', 'role', 'reception');

-- ===== TASKS =====
CREATE TABLE staff_tasks (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  title TEXT NOT NULL,
  description TEXT,
  priority TEXT NOT NULL DEFAULT 'normal' CHECK (priority IN ('low', 'normal', 'urgent')),
  target_type TEXT NOT NULL CHECK (target_type IN ('user', 'role', 'group', 'broadcast')),
  target_user_id INTEGER REFERENCES users(id),
  target_role TEXT,
  target_group_id INTEGER REFERENCES staff_groups(id),
  target_visit_id INTEGER REFERENCES visits(id),
  target_bed_id INTEGER REFERENCES beds(id),
  status TEXT NOT NULL DEFAULT 'open'
    CHECK (status IN ('open', 'assigned', 'in_progress', 'completed', 'cancelled', 'expired')),
  assigned_to_user_id INTEGER REFERENCES users(id),
  accepted_at TEXT,
  started_at TEXT,
  completed_at TEXT,
  completed_notes TEXT,
  created_by INTEGER NOT NULL REFERENCES users(id),
  expires_at TEXT,
  created_at TEXT NOT NULL DEFAULT (datetime('now')),
  CHECK (target_type <> 'user' OR target_user_id IS NOT NULL),
  CHECK (target_type <> 'role' OR target_role IS NOT NULL),
  CHECK (target_type <> 'group' OR target_group_id IS NOT NULL),
  CHECK (status = 'open' OR status IN ('cancelled', 'expired') OR assigned_to_user_id IS NOT NULL)
);
CREATE INDEX idx_staff_tasks_status ON staff_tasks(status);
CREATE INDEX idx_staff_tasks_role ON staff_tasks(target_role, status);
CREATE INDEX idx_staff_tasks_assignee ON staff_tasks(assigned_to_user_id, status);
CREATE INDEX idx_staff_tasks_creator ON staff_tasks(created_by, id);

CREATE TABLE staff_task_events (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  task_id INTEGER NOT NULL REFERENCES staff_tasks(id),
  event_type TEXT NOT NULL CHECK (event_type IN
    ('created', 'broadcast', 'accepted', 'started', 'completed', 'cancelled', 'expired', 'reassigned')),
  actor_user_id INTEGER NOT NULL REFERENCES users(id),
  notes TEXT,
  created_at TEXT NOT NULL DEFAULT (datetime('now'))
);
CREATE INDEX idx_staff_task_events_task ON staff_task_events(task_id, id);

-- Recipients of a task's broadcast, so "Task taken by …" reaches exactly
-- the people who were offered it.
CREATE TABLE staff_task_recipients (
  task_id INTEGER NOT NULL REFERENCES staff_tasks(id),
  user_id INTEGER NOT NULL REFERENCES users(id),
  PRIMARY KEY (task_id, user_id)
);
CREATE INDEX idx_staff_task_recipients_user ON staff_task_recipients(user_id);

CREATE TRIGGER staff_task_events_no_update BEFORE UPDATE ON staff_task_events
BEGIN
  SELECT RAISE(ABORT, 'task events are append-only');
END;
CREATE TRIGGER staff_task_events_no_delete BEFORE DELETE ON staff_task_events
BEGIN
  SELECT RAISE(ABORT, 'task events are append-only');
END;
