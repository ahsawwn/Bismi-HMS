-- Walk-in lab receipt: a desk-registered lab visit with no doctor and no token,
-- paid at once, with a printed reporting time.

-- visit_type has existed since 005 without a CHECK (ALTER TABLE cannot add one),
-- so the allowed values are held by triggers instead.
CREATE TRIGGER IF NOT EXISTS trg_visits_type_insert
BEFORE INSERT ON visits
WHEN NEW.visit_type NOT IN ('opd','ipd','walkin_lab','emergency')
BEGIN
  SELECT RAISE(ABORT, 'visit_type must be opd, ipd, walkin_lab or emergency');
END;
CREATE TRIGGER IF NOT EXISTS trg_visits_type_update
BEFORE UPDATE OF visit_type ON visits
WHEN NEW.visit_type NOT IN ('opd','ipd','walkin_lab','emergency')
BEGIN
  SELECT RAISE(ABORT, 'visit_type must be opd, ipd, walkin_lab or emergency');
END;

-- Per-test turnaround; NULL falls back to the category default below.
ALTER TABLE lab_tests ADD COLUMN turnaround_hours INTEGER
  CHECK (turnaround_hours IS NULL OR turnaround_hours BETWEEN 1 AND 720);

-- Stamped once when the walk-in order is paid, so a reprint shows the same time.
-- Host local time 'YYYY-MM-DD HH:MM:SS', like lab completed_at.
ALTER TABLE lab_orders ADD COLUMN report_due_at TEXT;

INSERT INTO settings (key, value) VALUES
  ('lab.turnaround.hematology_hours', '2'),
  ('lab.turnaround.biochemistry_hours', '4'),
  ('lab.turnaround.serology_hours', '24'),
  ('lab.turnaround.microbiology_hours', '48'),
  ('lab.turnaround.pathology_hours', '24'),
  ('lab.turnaround.urine_hours', '4'),
  ('lab.turnaround.default_hours', '24'),
  ('lab.turnaround.buffer_percent', '10'),
  ('pdf.engine.walkin_lab_receipt_80mm', 'printpdf')
ON CONFLICT(key) DO NOTHING;
