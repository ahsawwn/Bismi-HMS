-- Shift labels become configurable. The original 002 migration hard-coded
-- morning/evening/night in a CHECK constraint, so the shifts table is rebuilt
-- without that constraint and now references active definitions instead.
-- Appended after 014_token_sequences.sql; runs as user_version 17.

CREATE TABLE shift_definitions (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  code TEXT NOT NULL UNIQUE CHECK (length(code) BETWEEN 1 AND 40
                                   AND code GLOB '[a-z0-9]*'
                                   AND code NOT GLOB '*[^a-z0-9_-]*'),
  label TEXT NOT NULL CHECK (length(label) BETWEEN 1 AND 50),
  active INTEGER NOT NULL DEFAULT 1 CHECK (active IN (0, 1)),
  sort_order INTEGER NOT NULL DEFAULT 0 CHECK (sort_order >= 0),
  created_at TEXT NOT NULL DEFAULT (datetime('now')),
  updated_at TEXT NOT NULL DEFAULT (datetime('now'))
);

INSERT INTO shift_definitions (code, label, sort_order) VALUES
  ('morning', 'Morning', 0),
  ('evening', 'Evening', 1),
  ('night', 'Night', 2);

CREATE TABLE shifts_v17 (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  shift_type TEXT NOT NULL REFERENCES shift_definitions(code) ON UPDATE CASCADE,
  business_date TEXT NOT NULL,
  opened_at TEXT NOT NULL DEFAULT (datetime('now')),
  opened_by TEXT,
  opening_cash_paise INTEGER NOT NULL DEFAULT 0,
  closed_at TEXT,
  closed_by TEXT,
  closing_cash_expected_paise INTEGER,
  closing_cash_actual_paise INTEGER,
  notes TEXT
);

INSERT INTO shifts_v17 (
  id, shift_type, business_date, opened_at, opened_by, opening_cash_paise,
  closed_at, closed_by, closing_cash_expected_paise, closing_cash_actual_paise, notes
)
SELECT
  id, shift_type, business_date, opened_at, opened_by, opening_cash_paise,
  closed_at, closed_by, closing_cash_expected_paise, closing_cash_actual_paise, notes
FROM shifts;

DROP TABLE shifts;
ALTER TABLE shifts_v17 RENAME TO shifts;

CREATE UNIQUE INDEX idx_one_open_shift ON shifts((1)) WHERE closed_at IS NULL;
CREATE INDEX idx_shifts_date ON shifts(business_date);

-- A closed shift remains an immutable financial record after the rebuild.
CREATE TRIGGER prevent_closed_shift_delete
BEFORE DELETE ON shifts
WHEN OLD.closed_at IS NOT NULL
BEGIN
  SELECT RAISE(ABORT, 'a closed shift cannot be deleted');
END;
