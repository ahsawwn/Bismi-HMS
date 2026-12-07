-- Gynecology / obstetrics workflow (v41). Gated by the doctor's specialty in
-- gynec_service; no new role. Pregnancies are never deleted (status instead),
-- signed ultrasound reports are locked until reopened, images live on disk.

ALTER TABLE doctors ADD COLUMN specialty_detail TEXT;  -- e.g. "Gynecologist", "Obstetrician", "Both"

CREATE TABLE pregnancies (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  patient_id INTEGER NOT NULL REFERENCES patients(id),
  lmp_date TEXT NOT NULL,
  edd_date TEXT NOT NULL,                  -- LMP + 280 days, computed by the service
  edd_by_scan TEXT,                        -- corrected EDD from an ultrasound
  gravida INTEGER NOT NULL CHECK (gravida >= 1),
  para INTEGER NOT NULL DEFAULT 0 CHECK (para >= 0),
  abortions INTEGER NOT NULL DEFAULT 0 CHECK (abortions >= 0),
  living INTEGER NOT NULL DEFAULT 0 CHECK (living >= 0),
  blood_group TEXT,
  high_risk INTEGER NOT NULL DEFAULT 0,
  high_risk_reasons TEXT,                  -- JSON array of reasons
  status TEXT NOT NULL DEFAULT 'active'
    CHECK (status IN ('active','delivered','miscarried','terminated','transferred')),
  status_note TEXT,
  closed_at TEXT,
  created_by INTEGER REFERENCES users(id),
  created_at TEXT NOT NULL DEFAULT (datetime('now'))
);
CREATE INDEX idx_pregnancies_patient ON pregnancies(patient_id);
CREATE INDEX idx_pregnancies_status ON pregnancies(status);
CREATE UNIQUE INDEX idx_pregnancies_one_active ON pregnancies(patient_id) WHERE status = 'active';

CREATE TRIGGER pregnancies_no_delete BEFORE DELETE ON pregnancies
BEGIN
  SELECT RAISE(ABORT, 'PREGNANCY_NOT_DELETABLE');
END;

-- One ANC row per pregnancy per consult (visit); later saves update it.
CREATE TABLE anc_visits (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  pregnancy_id INTEGER NOT NULL REFERENCES pregnancies(id),
  visit_id INTEGER NOT NULL REFERENCES visits(id),
  gestation_weeks INTEGER,
  gestation_days INTEGER,
  fundal_height_cm INTEGER,
  fetal_heart_rate INTEGER,
  presentation TEXT CHECK (presentation IN ('cephalic','breech','transverse','variable') OR presentation IS NULL),
  weight_kg REAL,
  bp_systolic INTEGER,
  bp_diastolic INTEGER,
  edema TEXT CHECK (edema IN ('none','mild','moderate','severe') OR edema IS NULL),
  proteinuria TEXT CHECK (proteinuria IN ('nil','trace','1+','2+','3+') OR proteinuria IS NULL),
  hemoglobin REAL,
  fetal_movement TEXT CHECK (fetal_movement IN ('normal','reduced','absent') OR fetal_movement IS NULL),
  ultrasound_advised INTEGER NOT NULL DEFAULT 0,
  notes TEXT,
  recorded_by INTEGER REFERENCES users(id),
  created_at TEXT NOT NULL DEFAULT (datetime('now')),
  updated_at TEXT NOT NULL DEFAULT (datetime('now')),
  UNIQUE (pregnancy_id, visit_id)
);
CREATE INDEX idx_anc_pregnancy ON anc_visits(pregnancy_id);

CREATE TABLE ultrasound_reports (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  patient_id INTEGER NOT NULL REFERENCES patients(id),
  pregnancy_id INTEGER REFERENCES pregnancies(id),
  visit_id INTEGER REFERENCES visits(id),
  scan_date TEXT NOT NULL DEFAULT (datetime('now')),
  scan_type TEXT NOT NULL CHECK (scan_type IN (
    'obstetric_early','obstetric_dating','obstetric_anomaly','obstetric_growth','obstetric_doppler',
    'pelvic','transvaginal','follicular_study','other'
  )),
  performed_by INTEGER REFERENCES users(id),
  referral_reason TEXT,
  gestational_age_weeks INTEGER,
  gestational_age_days INTEGER,
  bpd_mm REAL,
  hc_mm REAL,
  ac_mm REAL,
  fl_mm REAL,
  efw_grams INTEGER,
  afi_cm REAL,
  fetal_heart_rate INTEGER,
  placenta_position TEXT,
  placenta_grade TEXT CHECK (placenta_grade IN ('0','I','II','III') OR placenta_grade IS NULL),
  fetal_presentation TEXT,
  number_of_fetuses INTEGER DEFAULT 1,
  uterus_size TEXT,
  ovaries_findings TEXT,
  free_fluid INTEGER NOT NULL DEFAULT 0,
  findings TEXT,
  impression TEXT,
  image_paths TEXT NOT NULL DEFAULT '[]',  -- JSON array of paths relative to the database folder
  signed_at TEXT,
  signed_by INTEGER REFERENCES users(id),
  reopened_at TEXT,
  reopened_by INTEGER REFERENCES users(id),
  reopen_reason TEXT,
  created_at TEXT NOT NULL DEFAULT (datetime('now'))
);
CREATE INDEX idx_us_reports_patient ON ultrasound_reports(patient_id);
CREATE INDEX idx_us_reports_pregnancy ON ultrasound_reports(pregnancy_id);
CREATE INDEX idx_us_reports_visit ON ultrasound_reports(visit_id);

-- A signed report changes only by being reopened (signed_at back to NULL).
CREATE TRIGGER ultrasound_signed_locked BEFORE UPDATE ON ultrasound_reports
WHEN OLD.signed_at IS NOT NULL AND NEW.signed_at IS NOT NULL
BEGIN
  SELECT RAISE(ABORT, 'ULTRASOUND_SIGNED');
END;

CREATE TRIGGER ultrasound_no_delete BEFORE DELETE ON ultrasound_reports
BEGIN
  SELECT RAISE(ABORT, 'ULTRASOUND_NOT_DELETABLE');
END;

CREATE TABLE deliveries (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  pregnancy_id INTEGER NOT NULL REFERENCES pregnancies(id),
  surgery_id INTEGER REFERENCES surgeries(id),
  delivery_date TEXT NOT NULL DEFAULT (datetime('now')),
  delivery_type TEXT NOT NULL CHECK (delivery_type IN ('svd','assisted_vaginal','c_section','breech','forceps','vacuum')),
  outcome TEXT NOT NULL CHECK (outcome IN ('live_birth','stillbirth','multiple_live','multiple_mixed')),
  baby_weight_grams INTEGER,
  apgar_1min INTEGER CHECK (apgar_1min BETWEEN 0 AND 10 OR apgar_1min IS NULL),
  apgar_5min INTEGER CHECK (apgar_5min BETWEEN 0 AND 10 OR apgar_5min IS NULL),
  sex TEXT CHECK (sex IN ('male','female','ambiguous') OR sex IS NULL),
  complications TEXT,
  blood_loss_ml INTEGER,
  notes TEXT,
  delivered_by INTEGER REFERENCES users(id),
  created_at TEXT NOT NULL DEFAULT (datetime('now'))
);
CREATE INDEX idx_deliveries_pregnancy ON deliveries(pregnancy_id);

-- Drug list for pregnancy-safety advice. Matched by brand or generic name;
-- a drug that is not here is "unknown" (neutral). Advisory only.
CREATE TABLE common_drugs (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  name TEXT NOT NULL UNIQUE COLLATE NOCASE,   -- brand as doctors type it
  generic_name TEXT,
  pregnancy_category TEXT CHECK (pregnancy_category IN ('A','B','C','D','X') OR pregnancy_category IS NULL),
  late_pregnancy_category TEXT CHECK (late_pregnancy_category IN ('A','B','C','D','X') OR late_pregnancy_category IS NULL),
  pregnancy_note TEXT,
  active INTEGER NOT NULL DEFAULT 1
);

INSERT INTO common_drugs (name, generic_name, pregnancy_category, late_pregnancy_category, pregnancy_note) VALUES
  ('Panadol', 'paracetamol', 'B', NULL, NULL),
  ('Calpol', 'paracetamol', 'B', NULL, NULL),
  ('Brufen', 'ibuprofen', 'C', 'D', 'Avoid in 3rd trimester (ductus closure, oligohydramnios)'),
  ('Ponstan', 'mefenamic acid', 'C', 'D', 'Avoid in 3rd trimester'),
  ('Voltral', 'diclofenac', 'C', 'D', 'Avoid in 3rd trimester'),
  ('Disprin', 'aspirin', 'C', 'D', 'Low dose only on obstetric advice; avoid analgesic doses in 3rd trimester'),
  ('Augmentin', 'amoxicillin + clavulanic acid', 'B', NULL, NULL),
  ('Amoxil', 'amoxicillin', 'B', NULL, NULL),
  ('Velosef', 'cefradine', 'B', NULL, NULL),
  ('Cefspan', 'cefixime', 'B', NULL, NULL),
  ('Rocephin', 'ceftriaxone', 'B', NULL, NULL),
  ('Azomax', 'azithromycin', 'B', NULL, NULL),
  ('Klaricid', 'clarithromycin', 'C', NULL, 'Use only if no safer macrolide'),
  ('Flagyl', 'metronidazole', 'B', NULL, 'Avoid high single doses in 1st trimester'),
  ('Ciproxin', 'ciprofloxacin', 'C', NULL, 'Avoid unless benefits outweigh risks'),
  ('Ciproflox', 'ciprofloxacin', 'C', NULL, 'Avoid unless benefits outweigh risks'),
  ('Tarivid', 'ofloxacin', 'C', NULL, 'Avoid unless benefits outweigh risks'),
  ('Vibramycin', 'doxycycline', 'D', NULL, 'Contraindicated: tooth discoloration and bone growth'),
  ('Doxycycline', 'doxycycline', 'D', NULL, 'Contraindicated: tooth discoloration and bone growth'),
  ('Tetracycline', 'tetracycline', 'D', NULL, 'Contraindicated: tooth discoloration and bone growth'),
  ('Septran', 'co-trimoxazole', 'C', 'D', 'Avoid in 1st trimester (folate antagonist) and near term'),
  ('Warfarin', 'warfarin', 'X', NULL, 'Contraindicated: embryopathy; switch to heparin'),
  ('Coumadin', 'warfarin', 'X', NULL, 'Contraindicated: embryopathy; switch to heparin'),
  ('Isotretinoin', 'isotretinoin', 'X', NULL, 'Contraindicated: severe birth defects'),
  ('Roaccutane', 'isotretinoin', 'X', NULL, 'Contraindicated: severe birth defects'),
  ('Methotrexate', 'methotrexate', 'X', NULL, 'Contraindicated'),
  ('Misoprostol', 'misoprostol', 'X', NULL, 'Contraindicated except for obstetric indications under supervision'),
  ('Cytotec', 'misoprostol', 'X', NULL, 'Contraindicated except for obstetric indications under supervision'),
  ('Lipiget', 'atorvastatin', 'X', NULL, 'Contraindicated: stop statins in pregnancy'),
  ('Atorva', 'atorvastatin', 'X', NULL, 'Contraindicated: stop statins in pregnancy'),
  ('Zocor', 'simvastatin', 'X', NULL, 'Contraindicated: stop statins in pregnancy'),
  ('Capoten', 'captopril', 'C', 'D', 'ACE inhibitor: avoid; fetal renal toxicity in 2nd/3rd trimester'),
  ('Enalapril', 'enalapril', 'C', 'D', 'ACE inhibitor: avoid; fetal renal toxicity in 2nd/3rd trimester'),
  ('Losartan', 'losartan', 'C', 'D', 'ARB: avoid; fetal renal toxicity in 2nd/3rd trimester'),
  ('Aldomet', 'methyldopa', 'B', NULL, 'Preferred antihypertensive in pregnancy'),
  ('Trandate', 'labetalol', 'C', NULL, 'Commonly used for pregnancy hypertension'),
  ('Adalat', 'nifedipine', 'C', NULL, NULL),
  ('Epival', 'valproate', 'D', NULL, 'Neural tube defects; specialist review needed'),
  ('Tegral', 'carbamazepine', 'D', NULL, 'Neural tube defects; specialist review needed'),
  ('Epanutin', 'phenytoin', 'D', NULL, 'Fetal hydantoin syndrome; specialist review needed'),
  ('Folic acid', 'folic acid', 'A', NULL, NULL),
  ('Folisure', 'folic acid', 'A', NULL, NULL),
  ('Ferrous sulfate', 'ferrous sulfate', 'A', NULL, NULL),
  ('Fefol', 'ferrous sulfate + folic acid', 'A', NULL, NULL),
  ('Calcium', 'calcium carbonate', 'A', NULL, NULL),
  ('Duphaston', 'dydrogesterone', 'B', NULL, NULL),
  ('Cyclogest', 'progesterone', 'B', NULL, NULL),
  ('Gravinate', 'dimenhydrinate', 'B', NULL, NULL),
  ('Maxolon', 'metoclopramide', 'B', NULL, NULL),
  ('Motilium', 'domperidone', 'C', NULL, 'Use with caution'),
  ('Risek', 'omeprazole', 'C', NULL, 'Generally considered safe; use lowest dose'),
  ('Zantac', 'ranitidine', 'B', NULL, NULL),
  ('Mucaine', 'antacid + oxetacaine', 'C', NULL, 'Use with caution'),
  ('Glucophage', 'metformin', 'B', NULL, NULL),
  ('Insulin', 'insulin', 'B', NULL, 'Preferred for diabetes in pregnancy'),
  ('Ventolin', 'salbutamol', 'C', NULL, 'Inhaled use acceptable'),
  ('Avil', 'pheniramine', 'C', NULL, 'Use with caution'),
  ('Softin', 'loratadine', 'B', NULL, NULL),
  ('Hydryllin', 'diphenhydramine + ammonium chloride', 'C', NULL, 'Use with caution'),
  ('Thyroxine', 'levothyroxine', 'A', NULL, 'Continue; dose often needs increase'),
  ('Neo-Mercazole', 'carbimazole', 'D', NULL, 'Avoid in 1st trimester; propylthiouracil preferred early'),
  ('Tramal', 'tramadol', 'C', 'D', 'Avoid near term (neonatal withdrawal)'),
  ('Diazepam', 'diazepam', 'D', NULL, 'Avoid; neonatal sedation and withdrawal'),
  ('Valium', 'diazepam', 'D', NULL, 'Avoid; neonatal sedation and withdrawal'),
  ('Fluconazole', 'fluconazole', 'D', NULL, 'Avoid high or prolonged doses'),
  ('Diflucan', 'fluconazole', 'D', NULL, 'Avoid high or prolonged doses'),
  ('Clexane', 'enoxaparin', 'B', NULL, 'Preferred anticoagulant in pregnancy');
