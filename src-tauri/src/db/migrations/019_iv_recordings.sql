-- Structured IV medication notes. A doctor records the clinical need; the
-- front desk converts the OPD visit into an indoor admission and assigns a bed.
-- No charges or billing fields are stored here.

CREATE TABLE IF NOT EXISTS iv_recordings (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  visit_id INTEGER NOT NULL REFERENCES visits(id) ON DELETE CASCADE,
  doctor_id INTEGER NOT NULL REFERENCES doctors(id) ON DELETE RESTRICT,
  medicine_name TEXT NOT NULL,
  dosage TEXT,
  frequency TEXT,
  reason TEXT,
  requires_ipd INTEGER NOT NULL DEFAULT 1 CHECK (requires_ipd IN (0, 1)),
  created_by TEXT NOT NULL,
  created_at TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE INDEX IF NOT EXISTS idx_iv_recordings_visit ON iv_recordings(visit_id);
CREATE INDEX IF NOT EXISTS idx_iv_recordings_pending ON iv_recordings(requires_ipd, created_at);
