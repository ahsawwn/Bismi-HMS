-- Staff group chat over the LAN. Applied as user_version 43.
-- Groups are the staff_groups of migration 038. Role groups have no member
-- rows: their members are the active users whose role profile matches, so a
-- new nurse or doctor is in "All Nurses" / "All Doctors" the moment the login
-- exists (and leaves when the login changes role or is deactivated).

CREATE TABLE chat_messages (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  group_id INTEGER NOT NULL REFERENCES staff_groups(id) ON DELETE CASCADE,
  sender_id INTEGER NOT NULL REFERENCES users(id),
  body TEXT NOT NULL,
  reply_to_id INTEGER REFERENCES chat_messages(id),
  created_at TEXT NOT NULL DEFAULT (datetime('now')),
  edited_at TEXT,
  deleted_at TEXT
);
CREATE INDEX idx_chat_group_created ON chat_messages(group_id, created_at DESC);
CREATE INDEX idx_chat_group_id ON chat_messages(group_id, id DESC);

CREATE TABLE chat_group_members_read (
  group_id INTEGER NOT NULL REFERENCES staff_groups(id) ON DELETE CASCADE,
  user_id INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  last_read_message_id INTEGER,
  last_read_at TEXT,
  PRIMARY KEY (group_id, user_id)
);

-- Attachments are v2: the table exists so the schema does not move later.
CREATE TABLE message_attachments (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  message_id INTEGER NOT NULL REFERENCES chat_messages(id) ON DELETE CASCADE,
  filename TEXT NOT NULL,
  mime_type TEXT,
  size_bytes INTEGER,
  file_path TEXT NOT NULL
);

INSERT OR IGNORE INTO staff_groups (name, group_type, role) VALUES
  ('All Doctors', 'role', 'doctor'),
  ('All Admins', 'role', 'admin');

-- History cannot be falsified: who/where/when never change, a body changes
-- only within 15 minutes of sending, a delete is final and only within
-- 1 minute. chat_service checks the same windows first, for a clear error.
CREATE TRIGGER chat_messages_fixed BEFORE UPDATE OF group_id, sender_id, reply_to_id, created_at
  ON chat_messages
BEGIN
  SELECT RAISE(ABORT, 'chat message sender, group and time are fixed');
END;
CREATE TRIGGER chat_messages_edit_window BEFORE UPDATE OF body ON chat_messages
  WHEN NEW.body IS NOT OLD.body
   AND (OLD.deleted_at IS NOT NULL OR datetime(OLD.created_at, '+15 minutes') < datetime('now'))
BEGIN
  SELECT RAISE(ABORT, 'chat messages can only be edited within 15 minutes');
END;
CREATE TRIGGER chat_messages_delete_window BEFORE UPDATE OF deleted_at ON chat_messages
  WHEN OLD.deleted_at IS NOT NULL
    OR (NEW.deleted_at IS NOT NULL AND datetime(OLD.created_at, '+1 minutes') < datetime('now'))
BEGIN
  SELECT RAISE(ABORT, 'chat messages can only be deleted within 1 minute');
END;
CREATE TRIGGER chat_messages_no_delete BEFORE DELETE ON chat_messages
BEGIN
  SELECT RAISE(ABORT, 'chat messages are soft-deleted only');
END;
