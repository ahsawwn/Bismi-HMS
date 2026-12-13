-- Migration 053: Lab test interpretations master table
-- Clinical interpretation text for abnormal lab results
-- MUST BE REVIEWED BY LICENSED PHYSICIAN BEFORE GO-LIVE
-- Interpretation text is medical advice — do not add without medical review

-- Create the interpretations table
CREATE TABLE lab_test_interpretations (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  lab_test_id INTEGER NOT NULL REFERENCES lab_tests(id) ON DELETE CASCADE,
  flag TEXT NOT NULL CHECK (flag IN ('low','high','critical_low','critical_high')),
  short_meaning TEXT NOT NULL,      -- e.g. 'Possible anemia'
  long_meaning TEXT,                -- e.g. 'Low hemoglobin is often seen in iron deficiency, blood loss, or chronic disease. Your doctor may recommend further tests.'
  severity TEXT NOT NULL DEFAULT 'note' CHECK (severity IN ('note','warning','urgent')),
  created_at TEXT NOT NULL DEFAULT (datetime('now')),
  reviewed_by_doctor_id INTEGER REFERENCES doctors(id),
  reviewed_at TEXT,
  UNIQUE (lab_test_id, flag)
);

-- Comment: The following seed data must be reviewed by the medical director
-- before this migration is applied to production. Do not ship without review.

-- Hemoglobin (HGB) — low
INSERT INTO lab_test_interpretations (lab_test_id, flag, short_meaning, long_meaning, severity)
SELECT id, 'low', 'Possible anemia',
       'Low hemoglobin can occur with iron deficiency, blood loss, or chronic illness.
Your doctor may recommend additional tests or treatment.',
       'warning'
FROM lab_tests WHERE code = 'HGB';

-- Hemoglobin (HGB) — high
INSERT INTO lab_test_interpretations (lab_test_id, flag, short_meaning, long_meaning, severity)
SELECT id, 'high', 'Elevated hemoglobin',
       'High hemoglobin can be caused by dehydration, smoking, or in rare cases,
blood disorders. Clinical correlation is needed.',
       'warning'
FROM lab_tests WHERE code = 'HGB';

-- WBC — low
INSERT INTO lab_test_interpretations (lab_test_id, flag, short_meaning, long_meaning, severity)
SELECT id, 'low', 'Low white blood cells',
       'Low WBC may indicate viral infection or reduced immunity.
Consult your physician if recurrent.',
       'warning'
FROM lab_tests WHERE code = 'WBC';

-- WBC — high
INSERT INTO lab_test_interpretations (lab_test_id, flag, short_meaning, long_meaning, severity)
SELECT id, 'high', 'Elevated white blood cells',
       'High WBC is often seen with infection or inflammation.',
       'warning'
FROM lab_tests WHERE code = 'WBC';

-- FBS (fasting blood sugar) — high
INSERT INTO lab_test_interpretations (lab_test_id, flag, short_meaning, long_meaning, severity)
SELECT id, 'high', 'Elevated fasting sugar',
       'Fasting glucose above 100 mg/dL may indicate prediabetes.
Above 126 mg/dL suggests diabetes (confirmed by repeat test).',
       'urgent'
FROM lab_tests WHERE code = 'FBS';

-- HbA1c — high
INSERT INTO lab_test_interpretations (lab_test_id, flag, short_meaning, long_meaning, severity)
SELECT id, 'high', 'Poor diabetic control',
       'HbA1c reflects average blood sugar over 3 months.
Above 7% suggests suboptimal diabetic control. Discuss with your physician.',
       'warning'
FROM lab_tests WHERE code = 'HBA1C';

-- Creatinine — high
INSERT INTO lab_test_interpretations (lab_test_id, flag, short_meaning, long_meaning, severity)
SELECT id, 'high', 'Reduced kidney function',
       'Elevated creatinine may indicate reduced kidney function.
Clinical context (hydration, medications, muscle mass) is important.',
       'warning'
FROM lab_tests WHERE code = 'CREAT';

-- LDL — high
INSERT INTO lab_test_interpretations (lab_test_id, flag, short_meaning, long_meaning, severity)
SELECT id, 'high', 'Elevated bad cholesterol',
       'High LDL cholesterol increases cardiovascular risk.
Diet changes and possibly medication may be recommended.',
       'warning'
FROM lab_tests WHERE code = 'LDL';

-- TSH — low
INSERT INTO lab_test_interpretations (lab_test_id, flag, short_meaning, long_meaning, severity)
SELECT id, 'low', 'Possible hyperthyroidism',
       'Low TSH may indicate an overactive thyroid.
Consult your physician for further evaluation.',
       'warning'
FROM lab_tests WHERE code = 'TSH';

-- TSH — high
INSERT INTO lab_test_interpretations (lab_test_id, flag, short_meaning, long_meaning, severity)
SELECT id, 'high', 'Possible hypothyroidism',
       'High TSH may indicate an underactive thyroid (common in women over 40).
Treatment is available.',
       'warning'
FROM lab_tests WHERE code = 'TSH';

-- Dengue NS1 — high (positive)
INSERT INTO lab_test_interpretations (lab_test_id, flag, short_meaning, long_meaning, severity)
SELECT id, 'high', 'Dengue positive',
       'Dengue NS1 positive confirms early dengue infection.
Seek immediate medical attention for monitoring and hydration.',
       'urgent'
FROM lab_tests WHERE code = 'NS1';

-- Add more interpretations as needed (Vit D, B12, ALT, AST, etc.)
-- Use the same pattern: SELECT from lab_tests WHERE code = 'XXX'

-- Mark interpretations as not yet reviewed by medical director
UPDATE lab_test_interpretations SET reviewed_by_doctor_id = NULL, reviewed_at = NULL;