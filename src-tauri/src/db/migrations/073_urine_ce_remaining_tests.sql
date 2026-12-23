-- Migration 073: complete the Urine Complete Examination (C/E) profile.
--
-- Step-0 diagnosis (this session) found migration 072 already added 14 new
-- urinalysis tests plus 4 reused legacy ones (URINE-PROT/GLU/WBC/RBC) to the
-- URINE-CE profile -- 18 of the ~20 distinct parameters a full Urine C/E
-- panel needs. Only two were missing: Odour (physical) and Yeast/Parasites
-- (microscopy). This migration adds just those two, additive only; it does
-- not touch any existing urine test, profile membership or price.
--
-- Reference values below ("Normal" / "Not seen") are conventional defaults
-- used as free-text pick options, not measured ranges; like 072's ranges,
-- they are a starting point only and have NOT been signed off by this
-- hospital's medical director -- flag for medical-director review.
CREATE TEMP TABLE _seed073_pre AS SELECT code FROM lab_tests WHERE code IS NOT NULL;

INSERT OR IGNORE INTO lab_tests (code, name, category, sample_type, price_paise, unit, result_type, formula) VALUES ('URINE_ODOR', 'Odour', 'urinalysis', 'urine', 0, NULL, 'text', NULL);
INSERT OR IGNORE INTO lab_tests (code, name, category, sample_type, price_paise, unit, result_type, formula) VALUES ('URINE_YEAST', 'Yeast / Parasites', 'urinalysis', 'urine', 0, NULL, 'text', NULL);

INSERT INTO lab_reference_ranges (lab_test_id, gender, age_min_months, age_max_months, min_value, max_value, text_range, unit, sort_order) SELECT id, NULL, NULL, NULL, NULL, NULL, 'Normal|Ammoniacal|Foul|Fruity', NULL, 0 FROM lab_tests WHERE code = 'URINE_ODOR' AND code NOT IN (SELECT code FROM _seed073_pre);
INSERT INTO lab_reference_ranges (lab_test_id, gender, age_min_months, age_max_months, min_value, max_value, text_range, unit, sort_order) SELECT id, NULL, NULL, NULL, NULL, NULL, 'Not Seen|Seen', NULL, 0 FROM lab_tests WHERE code = 'URINE_YEAST' AND code NOT IN (SELECT code FROM _seed073_pre);

-- Add both to the existing URINE-CE profile. Existing 18 members are
-- untouched by INSERT OR IGNORE.
INSERT OR IGNORE INTO lab_profile_items (profile_id, lab_test_id)
  SELECT p.id, t.id FROM lab_profiles p, lab_tests t
  WHERE p.code = 'URINE-CE' AND t.code IN ('URINE_ODOR', 'URINE_YEAST');

-- Same urine container as the rest of the panel.
INSERT OR IGNORE INTO lab_test_vials (lab_test_id, vial_type_id, volume_ml, quantity)
  SELECT t.id, vt.id, 50.0, 1
  FROM lab_tests t, vial_types vt
  WHERE t.code IN ('URINE_ODOR', 'URINE_YEAST') AND vt.code = 'URINE';

DROP TABLE _seed073_pre;
