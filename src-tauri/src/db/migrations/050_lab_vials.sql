-- Migration 050: Lab vial catalog and test vial mappings
-- Vial type catalog for tracking which sample tubes each test needs

-- Create vial_types table
CREATE TABLE vial_types (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  code TEXT NOT NULL UNIQUE,        -- 'EDTA', 'SERUM', 'CITRATE', 'FLUORIDE', 'URINE', 'HEPARIN'
  name TEXT NOT NULL,               -- 'EDTA (Lavender top)'
  cap_color TEXT,                   -- hex for UI display
  default_volume_ml REAL,           -- usual draw volume, e.g. 3.0
  common_uses TEXT,                 -- help text for admin, e.g. 'CBC, HbA1c'
  active INTEGER NOT NULL DEFAULT 1,
  sort_order INTEGER NOT NULL DEFAULT 100,
  created_at TEXT NOT NULL DEFAULT (datetime('now'))
);

-- Create lab_test_vials table (many-to-many: which vials each test needs)
CREATE TABLE lab_test_vials (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  lab_test_id INTEGER NOT NULL REFERENCES lab_tests(id) ON DELETE CASCADE,
  vial_type_id INTEGER NOT NULL REFERENCES vial_types(id),
  volume_ml REAL NOT NULL,          -- how much sample into this vial for this test
  quantity INTEGER NOT NULL DEFAULT 1,   -- some tests need multiple tubes of same type
  notes TEXT,                       -- e.g. 'must be fasting'
  UNIQUE (lab_test_id, vial_type_id, volume_ml)
);

CREATE INDEX idx_ltv_test ON lab_test_vials(lab_test_id);

-- Seed standard Pakistani lab vial types
INSERT INTO vial_types (code, name, cap_color, default_volume_ml, common_uses, sort_order) VALUES
  ('EDTA', 'EDTA (Lavender top)', '#9B59B6', 3.0, 'CBC, HbA1c, ESR', 10),
  ('SERUM', 'Serum (Red top)', '#E74C3C', 5.0, 'Most biochemistry: LFT, RFT, Lipids, TFT', 20),
  ('SERUM-GEL', 'Serum Gel (Gold top)', '#F1C40F', 5.0, 'Screening biochemistry, hormones', 25),
  ('CITRATE', 'Sodium Citrate (Blue top)', '#3498DB', 2.7, 'PT/INR, APTT, coagulation', 30),
  ('FLUORIDE', 'Sodium Fluoride (Grey top)', '#95A5A6', 2.0, 'Fasting glucose (FBS), OGTT', 40),
  ('HEPARIN', 'Lithium Heparin (Green top)', '#27AE60', 3.0, 'Blood gases, ammonia, some electrolytes', 50),
  ('URINE', 'Urine Container (Sterile)', '#F39C12', 50.0, 'Urine C/E, Urine for microalbumin', 60),
  ('URINE-24H', '24-Hour Urine Container', '#E67E22', 1000.0, '24h creatinine clearance, protein', 70),
  ('STOOL', 'Stool Container', '#8E44AD', 10.0, 'Stool C/E, Occult blood', 80),
  ('SWAB', 'Swab Container (Sterile)', '#16A085', 1.0, 'Throat swab, wound swab culture', 90);

-- Seed standard vial mappings for existing tests (data migration)

-- CBC profile (HGB, HCT, RBC, WBC, PLT, MCV, MCH, MCHC) -> 1 EDTA 3ml
INSERT INTO lab_test_vials (lab_test_id, vial_type_id, volume_ml, quantity)
SELECT lt.id, vt.id, 3.0, 1
FROM lab_tests lt, vial_types vt
WHERE lt.code IN ('HGB','HCT','RBC','WBC','PLT','MCV','MCH','MCHC')
  AND vt.code = 'EDTA';

-- FBS -> 1 Fluoride 2ml
INSERT INTO lab_test_vials (lab_test_id, vial_type_id, volume_ml, quantity)
SELECT lt.id, vt.id, 2.0, 1
FROM lab_tests lt, vial_types vt
WHERE lt.code = 'FBS' AND vt.code = 'FLUORIDE';

-- HbA1c -> 1 EDTA 3ml
INSERT INTO lab_test_vials (lab_test_id, vial_type_id, volume_ml, quantity)
SELECT lt.id, vt.id, 3.0, 1
FROM lab_tests lt, vial_types vt
WHERE lt.code = 'HBA1C' AND vt.code = 'EDTA';

-- LFT, RFT, Lipids, TFT -> 1 Serum 5ml each
INSERT INTO lab_test_vials (lab_test_id, vial_type_id, volume_ml, quantity)
SELECT lt.id, vt.id, 5.0, 1
FROM lab_tests lt, vial_types vt
WHERE lt.code IN ('ALT','AST','ALP','TBIL','UREA','CREAT','URIC','NA','K','CHOL','TG','HDL','LDL','VLDL','TSH','T3','T4')
  AND vt.code = 'SERUM';

-- Blood Group -> 1 EDTA 3ml
INSERT INTO lab_test_vials (lab_test_id, vial_type_id, volume_ml, quantity)
SELECT lt.id, vt.id, 3.0, 1
FROM lab_tests lt, vial_types vt
WHERE lt.code = 'BLOOD-GRP' AND vt.code = 'EDTA';

-- Urine tests -> 1 Urine container
INSERT INTO lab_test_vials (lab_test_id, vial_type_id, volume_ml, quantity)
SELECT lt.id, vt.id, 50.0, 1
FROM lab_tests lt, vial_types vt
WHERE lt.code IN ('URINE-PROT','URINE-GLU','URINE-WBC','URINE-RBC','URINE-CE')
  AND vt.code = 'URINE';

-- Coagulation -> 1 Citrate 2.7ml
INSERT INTO lab_test_vials (lab_test_id, vial_type_id, volume_ml, quantity)
SELECT lt.id, vt.id, 2.7, 1
FROM lab_tests lt, vial_types vt
WHERE lt.code IN ('PT','INR','APTT') AND vt.code = 'CITRATE';