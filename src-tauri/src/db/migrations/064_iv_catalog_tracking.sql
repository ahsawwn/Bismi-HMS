-- IV fluid/additive catalog with defaults and pricing, for fast doctor
-- ordering, plus running-order tracking (start/pause/complete, additives,
-- append-only notes) on iv_recordings. Applied as user_version 68.
--
-- Pricing lives only on the catalog tables and is used once, at order time,
-- to book one pharmacy charge. It is never stored on iv_recordings and never
-- returned on an IvRecording read, so nurse and patient-level IV reads stay
-- money-free like every other IV screen.

CREATE TABLE iv_fluids (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  name TEXT NOT NULL,
  short_name TEXT NOT NULL UNIQUE,
  default_volume_ml INTEGER,
  default_rate_ml_hr INTEGER,
  price_paise INTEGER NOT NULL DEFAULT 0 CHECK (price_paise >= 0),
  common_additive_ids TEXT NOT NULL DEFAULT '[]',
  active INTEGER NOT NULL DEFAULT 1 CHECK (active IN (0, 1))
);

CREATE TABLE iv_additives (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  name TEXT NOT NULL,
  short_name TEXT NOT NULL UNIQUE,
  default_dose TEXT,
  price_paise INTEGER NOT NULL DEFAULT 0 CHECK (price_paise >= 0),
  active INTEGER NOT NULL DEFAULT 1 CHECK (active IN (0, 1))
);

-- Ids 1-6, so iv_fluids.common_additive_ids below can reference them.
INSERT INTO iv_additives (name, short_name, default_dose, price_paise) VALUES
  ('Potassium Chloride', 'KCl', '10 mEq', 8000),
  ('Vitamin C', 'Vit C', '500 mg', 6000),
  ('Ranitidine', 'Ranitidine', '50 mg', 5000),
  ('Calcium Gluconate', 'Ca Gluconate', '10 ml', 9000),
  ('Vitamin B Complex', 'Vit B Complex', '1 amp', 7000),
  ('Insulin (Regular)', 'Insulin R', 'per sliding scale', 5000);

INSERT INTO iv_fluids
  (name, short_name, default_volume_ml, default_rate_ml_hr, price_paise, common_additive_ids) VALUES
  ('Normal Saline', 'NS', 500, 100, 15000, '[1,2,3]'),
  ('Ringer''s Lactate', 'RL', 500, 100, 15000, '[1,4]'),
  ('Dextrose 5% in Water', 'D5W', 500, 100, 16000, '[5,1]'),
  ('Dextrose 10% in Water', 'D10W', 500, 100, 17000, '[]'),
  ('Dextrose 5% in Normal Saline', 'D5NS', 500, 100, 17000, '[6]'),
  ('Dextrose 5% in Ringer''s Lactate', 'D5RL', 500, 100, 17000, '[]'),
  ('Half-Normal Saline', 'Half-NS', 500, 100, 15000, '[1]');

ALTER TABLE iv_recordings ADD COLUMN fluid_id INTEGER REFERENCES iv_fluids(id);
ALTER TABLE iv_recordings ADD COLUMN volume_ml INTEGER;
ALTER TABLE iv_recordings ADD COLUMN rate_ml_hr INTEGER;
ALTER TABLE iv_recordings ADD COLUMN started_at TEXT;
ALTER TABLE iv_recordings ADD COLUMN paused_at TEXT;
ALTER TABLE iv_recordings ADD COLUMN pause_reason TEXT;
ALTER TABLE iv_recordings ADD COLUMN completed_at TEXT;

CREATE TABLE iv_recording_additives (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  iv_recording_id INTEGER NOT NULL REFERENCES iv_recordings(id) ON DELETE CASCADE,
  additive_id INTEGER REFERENCES iv_additives(id),
  name TEXT NOT NULL,
  dose TEXT
);
CREATE INDEX idx_iv_recording_additives_recording ON iv_recording_additives(iv_recording_id);

-- Free-text notes a nurse (or the ordering doctor) adds while an IV is
-- running, same append-only shape as admission_notes.
CREATE TABLE iv_notes (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  iv_recording_id INTEGER NOT NULL REFERENCES iv_recordings(id) ON DELETE CASCADE,
  note TEXT NOT NULL,
  created_at TEXT NOT NULL DEFAULT (datetime('now')),
  created_by INTEGER NOT NULL REFERENCES users(id)
);
CREATE INDEX idx_iv_notes_recording ON iv_notes(iv_recording_id, id);

CREATE TRIGGER iv_notes_no_update BEFORE UPDATE ON iv_notes
BEGIN
  SELECT RAISE(ABORT, 'IV notes are append-only');
END;
CREATE TRIGGER iv_notes_no_delete BEFORE DELETE ON iv_notes
BEGIN
  SELECT RAISE(ABORT, 'IV notes are append-only');
END;
