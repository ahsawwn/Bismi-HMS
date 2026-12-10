-- Doctor/staff commission shares, home visits, lab-only (referral) tests and
-- the WhatsApp share target for the external lab (IDC).

-- Current share config, shown on the Settings forms. The rate history below is
-- what the earnings ledger reads, so a change never rewrites earlier days.
ALTER TABLE doctors ADD COLUMN share_enabled INTEGER NOT NULL DEFAULT 0;
ALTER TABLE doctors ADD COLUMN consultation_share_percent REAL NOT NULL DEFAULT 0
  CHECK (consultation_share_percent BETWEEN 0 AND 100);
ALTER TABLE doctors ADD COLUMN lab_share_percent REAL NOT NULL DEFAULT 0
  CHECK (lab_share_percent BETWEEN 0 AND 100);
ALTER TABLE doctors ADD COLUMN home_visit_share_percent REAL NOT NULL DEFAULT 0
  CHECK (home_visit_share_percent BETWEEN 0 AND 100);
ALTER TABLE doctors ADD COLUMN home_visit_enabled INTEGER NOT NULL DEFAULT 0;
ALTER TABLE doctors ADD COLUMN base_salary_paise INTEGER NOT NULL DEFAULT 0
  CHECK (base_salary_paise >= 0);

-- Lab techs and nurses who take a share; staff.monthly_salary_paise is the base.
ALTER TABLE staff ADD COLUMN share_enabled INTEGER NOT NULL DEFAULT 0;
ALTER TABLE staff ADD COLUMN lab_share_percent REAL NOT NULL DEFAULT 0
  CHECK (lab_share_percent BETWEEN 0 AND 100);

-- One row per subject per day the config was saved. A day's earnings use the
-- newest row whose effective_from is on or before that day, so shares are never
-- applied retroactively: days before the first row earn nothing.
CREATE TABLE share_rates (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  subject_type TEXT NOT NULL CHECK (subject_type IN ('doctor','staff')),
  subject_id INTEGER NOT NULL,
  effective_from TEXT NOT NULL,              -- host local YYYY-MM-DD
  share_enabled INTEGER NOT NULL DEFAULT 0,
  consultation_percent REAL NOT NULL DEFAULT 0 CHECK (consultation_percent BETWEEN 0 AND 100),
  lab_percent REAL NOT NULL DEFAULT 0 CHECK (lab_percent BETWEEN 0 AND 100),
  home_visit_percent REAL NOT NULL DEFAULT 0 CHECK (home_visit_percent BETWEEN 0 AND 100),
  created_by TEXT,
  created_at TEXT NOT NULL DEFAULT (datetime('now')),
  UNIQUE (subject_type, subject_id, effective_from)
);
CREATE INDEX idx_share_rates_subject ON share_rates(subject_type, subject_id, effective_from);

-- Home visits join the allowed visit types (held by triggers since 046).
DROP TRIGGER IF EXISTS trg_visits_type_insert;
DROP TRIGGER IF EXISTS trg_visits_type_update;
CREATE TRIGGER trg_visits_type_insert
BEFORE INSERT ON visits
WHEN NEW.visit_type NOT IN ('opd','ipd','walkin_lab','emergency','home_visit')
BEGIN
  SELECT RAISE(ABORT, 'visit_type must be opd, ipd, walkin_lab, emergency or home_visit');
END;
CREATE TRIGGER trg_visits_type_update
BEFORE UPDATE OF visit_type ON visits
WHEN NEW.visit_type NOT IN ('opd','ipd','walkin_lab','emergency','home_visit')
BEGIN
  SELECT RAISE(ABORT, 'visit_type must be opd, ipd, walkin_lab, emergency or home_visit');
END;

-- 'lab_only' tests are referred to an external lab and ordered only through the
-- lab's referral flow: hidden from reception and doctor pickers.
ALTER TABLE lab_tests ADD COLUMN visibility TEXT NOT NULL DEFAULT 'all'
  CHECK (visibility IN ('all','lab_only'));

-- A referral order is sent out to the external lab; the share stamp is the last
-- time someone opened WhatsApp with its details.
ALTER TABLE lab_orders ADD COLUMN is_referral INTEGER NOT NULL DEFAULT 0;
ALTER TABLE lab_orders ADD COLUMN referral_shared_at TEXT;
ALTER TABLE lab_orders ADD COLUMN referral_sample_collected INTEGER NOT NULL DEFAULT 0;

INSERT OR IGNORE INTO lab_tests (code, name, category, sample_type, price_paise, unit, result_type)
VALUES
  ('VITD', 'Vitamin D (25-OH)', 'biochemistry', 'blood', 350000, 'ng/mL', 'numeric'),
  ('VITB12', 'Vitamin B12', 'biochemistry', 'blood', 250000, 'pg/mL', 'numeric');

UPDATE lab_tests SET visibility = 'lab_only'
WHERE UPPER(code) IN ('VITD','VITB12','HBA1C','TSH','T3','T4');

INSERT INTO settings (key, value) VALUES
  ('whatsapp.idc_number', ''),
  ('whatsapp.idc_name', 'IDC Representative'),
  ('whatsapp.enabled', 'true'),
  ('earning.snapshot_locked', 'false')
ON CONFLICT(key) DO NOTHING;
