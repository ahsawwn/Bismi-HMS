-- Patient registration and discovery. Additive only.
-- Set only on rows that came in through Settings -> Data Import.
ALTER TABLE patients ADD COLUMN imported_at TEXT;

-- "Recent patients": the last time each user opened or registered a patient.
-- viewed_at is server local time, so "today" means the hospital's day.
CREATE TABLE patient_views (
  user_id INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  patient_id INTEGER NOT NULL REFERENCES patients(id) ON DELETE CASCADE,
  viewed_at TEXT NOT NULL,
  PRIMARY KEY (user_id, patient_id)
);
CREATE INDEX idx_patient_views_recent ON patient_views(user_id, viewed_at);
