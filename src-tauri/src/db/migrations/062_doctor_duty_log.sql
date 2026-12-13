ALTER TABLE doctors ADD COLUMN off_duty_reason TEXT;
ALTER TABLE doctors ADD COLUMN off_duty_since TEXT;

CREATE TABLE duty_status_log (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  doctor_id INTEGER NOT NULL REFERENCES doctors(id),
  status TEXT NOT NULL CHECK (status IN ('on_duty', 'off_duty')),
  reason TEXT,
  changed_at TEXT NOT NULL DEFAULT (datetime('now'))
);
CREATE INDEX idx_duty_log_doctor ON duty_status_log(doctor_id, changed_at DESC);
