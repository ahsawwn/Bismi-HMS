-- OPD vitals: a nurse records vitals for an out-patient visit, not only an
-- admission. SQLite cannot relax NOT NULL in place, so patient_vitals is rebuilt
-- (the runner has foreign_keys OFF here). Every existing row keeps its id.
CREATE TABLE patient_vitals_new (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  admission_id INTEGER REFERENCES admissions(id),
  visit_id INTEGER REFERENCES visits(id),
  recorded_at TEXT NOT NULL DEFAULT (datetime('now')),
  recorded_by INTEGER NOT NULL REFERENCES users(id),
  temperature_c REAL,
  pulse_bpm INTEGER,
  bp_systolic INTEGER,
  bp_diastolic INTEGER,
  spo2 INTEGER,
  respiratory_rate INTEGER,
  blood_sugar_mgdl INTEGER,
  weight_kg REAL,
  height_cm REAL,
  pain_score INTEGER CHECK (pain_score BETWEEN 0 AND 10),
  notes TEXT,
  created_at TEXT NOT NULL DEFAULT (datetime('now')),
  CHECK (admission_id IS NOT NULL OR visit_id IS NOT NULL)
);
INSERT INTO patient_vitals_new (
  id, admission_id, visit_id, recorded_at, recorded_by, temperature_c, pulse_bpm,
  bp_systolic, bp_diastolic, spo2, respiratory_rate, blood_sugar_mgdl, weight_kg,
  height_cm, pain_score, notes, created_at
)
SELECT id, admission_id, NULL, recorded_at, recorded_by, temperature_c, pulse_bpm,
       bp_systolic, bp_diastolic, spo2, respiratory_rate, blood_sugar_mgdl, weight_kg,
       NULL, pain_score, notes, created_at
FROM patient_vitals;
DROP TABLE patient_vitals;
ALTER TABLE patient_vitals_new RENAME TO patient_vitals;
CREATE INDEX idx_patient_vitals_admission ON patient_vitals(admission_id, recorded_at);
CREATE INDEX idx_vitals_visit_date ON patient_vitals(visit_id, recorded_at DESC);

-- What the prescription prints (Settings → Doctors).
INSERT INTO settings (key, value) VALUES
  ('prescription.show_vitals', 'true'),
  ('prescription.show_advised_tests', 'true')
ON CONFLICT(key) DO NOTHING;
