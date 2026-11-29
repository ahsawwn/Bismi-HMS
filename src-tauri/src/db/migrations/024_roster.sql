-- Duty rosters: one row per staff member per day. Roster notifications are
-- created only through services::notification_worker (enqueue_and_broadcast).
-- Appended after 023_notification_queue.sql; runs as user_version 28.
-- Staff reach their user account through users.staff_id (005_auth_queue_ui.sql).

CREATE TABLE duty_rosters (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  staff_id INTEGER NOT NULL REFERENCES staff(id),
  roster_date TEXT NOT NULL,
  shift_type TEXT NOT NULL CHECK (shift_type IN ('morning','evening','night','off')),
  start_time TEXT,
  end_time TEXT,
  notes TEXT,
  created_by INTEGER REFERENCES users(id),
  created_at TEXT NOT NULL DEFAULT (datetime('now')),
  -- Set when the 30-minute shift reminder was enqueued; cleared when the
  -- shift type or start time changes so a moved shift is reminded again.
  reminder_sent_at TEXT,
  UNIQUE (staff_id, roster_date)
);
CREATE INDEX idx_roster_date ON duty_rosters(roster_date);
CREATE INDEX idx_roster_staff_date ON duty_rosters(staff_id, roster_date);
