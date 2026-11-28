-- Explicit on-duty state for doctors and durable handoffs from reception.
-- Appended after 011_print_requests.sql; runs as user_version 14.

ALTER TABLE doctors ADD COLUMN on_duty INTEGER NOT NULL DEFAULT 0;
CREATE INDEX idx_doctors_on_duty ON doctors(on_duty);

CREATE TABLE doctor_notifications (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  doctor_id INTEGER NOT NULL REFERENCES doctors(id),
  token_id INTEGER REFERENCES visit_tokens(id),
  kind TEXT NOT NULL CHECK (kind IN ('token_issued')),
  title TEXT NOT NULL,
  body TEXT NOT NULL,
  read_at TEXT,
  created_at TEXT NOT NULL DEFAULT (datetime('now'))
);
CREATE INDEX idx_doctor_notifications_doctor
  ON doctor_notifications(doctor_id, created_at DESC, id DESC);
