-- Each doctor starts at T-001 on a new business date. The old table had one
-- global sequence per date, so this rebuild scopes uniqueness to the doctor
-- while preserving token ids, statuses and doctor notifications.
-- Appended after 013_printing_settings.sql; runs as user_version 16.

DROP TABLE IF EXISTS temp.bch_token_notifications_v16;
CREATE TEMP TABLE bch_token_notifications_v16 AS
  SELECT * FROM doctor_notifications WHERE token_id IS NOT NULL;
DELETE FROM doctor_notifications WHERE token_id IS NOT NULL;

CREATE TABLE visit_tokens_v16 (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  visit_id INTEGER NOT NULL REFERENCES visits(id) ON DELETE CASCADE,
  doctor_id INTEGER NOT NULL REFERENCES doctors(id),
  token_number INTEGER NOT NULL,
  business_date TEXT NOT NULL,
  status TEXT NOT NULL DEFAULT 'waiting'
    CHECK (status IN ('waiting', 'in_consult', 'done', 'skipped', 'cancelled')),
  called_at TEXT,
  completed_at TEXT,
  created_at TEXT NOT NULL DEFAULT (datetime('now')),
  UNIQUE (business_date, doctor_id, token_number)
);
INSERT INTO visit_tokens_v16 (
  id, visit_id, doctor_id, token_number, business_date,
  status, called_at, completed_at, created_at
)
SELECT id, visit_id, doctor_id, token_number, business_date,
       status, called_at, completed_at, created_at
FROM visit_tokens;

DROP TABLE visit_tokens;
ALTER TABLE visit_tokens_v16 RENAME TO visit_tokens;

DELETE FROM sqlite_sequence WHERE name = 'visit_tokens';
INSERT INTO sqlite_sequence (name, seq)
  SELECT 'visit_tokens', COALESCE(MAX(id), 0) FROM visit_tokens;

CREATE INDEX idx_visit_tokens_day_doctor ON visit_tokens(business_date, doctor_id, status);
CREATE INDEX idx_visit_tokens_status ON visit_tokens(status);
CREATE INDEX idx_visit_tokens_business_date ON visit_tokens(business_date);
CREATE UNIQUE INDEX idx_visit_tokens_visit_one ON visit_tokens(visit_id);

INSERT INTO doctor_notifications (
  id, doctor_id, token_id, kind, title, body, read_at, created_at
)
SELECT id, doctor_id, token_id, kind, title, body, read_at, created_at
FROM bch_token_notifications_v16;
DROP TABLE bch_token_notifications_v16;

UPDATE sqlite_sequence
SET seq = (SELECT COALESCE(MAX(id), 0) FROM doctor_notifications)
WHERE name = 'doctor_notifications';
