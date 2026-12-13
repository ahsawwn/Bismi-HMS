-- Migration 063: nurse duty status (on/paused/off), its log, and the
-- optional nurse assigned to a home visit. Separate from doctors'
-- on_duty/off_duty_reason/duty_status_log (062), which stays untouched.
ALTER TABLE users ADD COLUMN nurse_duty_status TEXT NOT NULL DEFAULT 'off'
  CHECK (nurse_duty_status IN ('on', 'paused', 'off'));

CREATE TABLE nurse_duty_log (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  user_id INTEGER NOT NULL REFERENCES users(id),
  status TEXT NOT NULL CHECK (status IN ('on', 'paused', 'off')),
  reason TEXT,
  changed_at TEXT NOT NULL DEFAULT (datetime('now'))
);
CREATE INDEX idx_nurse_duty_log_user ON nurse_duty_log(user_id, changed_at DESC);
