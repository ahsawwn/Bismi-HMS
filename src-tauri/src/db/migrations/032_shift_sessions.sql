-- Shifts become per-user working sessions. Appended after 031_night_pharmacy.sql;
-- runs as user_version 36.
--
-- Before this, idx_one_open_shift (002, rebuilt in 015) allowed one open shift
-- for the whole hospital. There was never a one-shift-per-business_date index;
-- the only limit was that global one, and it is replaced by one open shift per
-- user. A user may open any number of shifts a day, one after another.

DROP INDEX IF EXISTS idx_one_open_shift;

ALTER TABLE shifts ADD COLUMN user_id INTEGER REFERENCES users(id);
UPDATE shifts SET user_id = (SELECT id FROM users WHERE users.username = shifts.opened_by);

CREATE UNIQUE INDEX idx_one_open_shift_per_user
  ON shifts(user_id) WHERE closed_at IS NULL AND user_id IS NOT NULL;
CREATE INDEX idx_shifts_user_date ON shifts(user_id, business_date);

-- A session is one stretch of work inside a shift. Pause ends it, resume starts
-- the next one, close ends the last one.
CREATE TABLE shift_sessions (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  shift_id INTEGER NOT NULL REFERENCES shifts(id),
  user_id INTEGER NOT NULL REFERENCES users(id),
  started_at TEXT NOT NULL DEFAULT (datetime('now')),
  ended_at TEXT,
  ended_reason TEXT CHECK (ended_reason IN ('paused','closed','auto','crashed')),
  opening_cash_paise INTEGER,
  closing_cash_paise INTEGER,
  notes TEXT,
  CHECK ((ended_at IS NULL) = (ended_reason IS NULL))
);
CREATE INDEX idx_shift_sessions_shift ON shift_sessions(shift_id);
CREATE INDEX idx_shift_sessions_user ON shift_sessions(user_id, started_at);
-- Nobody works two sessions at once.
CREATE UNIQUE INDEX idx_one_running_session_per_user
  ON shift_sessions(user_id) WHERE ended_at IS NULL;

ALTER TABLE shifts ADD COLUMN pause_reason TEXT;
ALTER TABLE shifts ADD COLUMN paused_at TEXT;
-- Set when an admin paused it, so the owner sees who stopped them.
ALTER TABLE shifts ADD COLUMN paused_by TEXT;
ALTER TABLE shifts ADD COLUMN scheduled_start_time TEXT;
ALTER TABLE shifts ADD COLUMN late_minutes INTEGER DEFAULT 0;
ALTER TABLE shifts ADD COLUMN total_worked_minutes INTEGER DEFAULT 0;
-- closed = owner (with OTP) or admin; forced = admin closed someone else's;
-- auto = the stale-shift sweep. NULL on shifts closed before this migration.
ALTER TABLE shifts ADD COLUMN close_reason TEXT
  CHECK (close_reason IS NULL OR close_reason IN ('closed','forced','auto'));

ALTER TABLE attendance ADD COLUMN shift_session_id INTEGER REFERENCES shift_sessions(id);

-- Shifts open at upgrade time keep working: each gets a first, running session.
INSERT INTO shift_sessions (shift_id, user_id, started_at, opening_cash_paise)
SELECT id, user_id, opened_at, opening_cash_paise
FROM shifts WHERE closed_at IS NULL AND user_id IS NOT NULL;

-- Older closed shifts had no pauses, so open-to-close is their worked time.
-- They get no session rows; their money and dates are untouched.
UPDATE shifts
SET total_worked_minutes =
  CAST((julianday(closed_at) - julianday(opened_at)) * 24 * 60 AS INTEGER)
WHERE closed_at IS NOT NULL;

-- Worked minutes per user per business date, across all of that day's shifts.
-- A running session counts up to now.
CREATE VIEW v_user_working_hours AS
SELECT
  ss.user_id AS user_id,
  s.business_date AS work_date,
  COUNT(*) AS session_count,
  SUM(
    CAST(
      (julianday(COALESCE(ss.ended_at, datetime('now'))) - julianday(ss.started_at)) * 24 * 60
    AS INTEGER)
  ) AS total_minutes
FROM shift_sessions ss
JOIN shifts s ON s.id = ss.shift_id
GROUP BY ss.user_id, s.business_date;
