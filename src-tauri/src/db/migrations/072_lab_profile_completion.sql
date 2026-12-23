-- Migration 072: complete the CBC/LFT/RFT/Lipid profiles and add a Urine
-- Complete Examination profile. Additive only: no existing test code, profile
-- membership or price is changed. New component tests priced at 0 — they are
-- sold only inside their profile's bundle price, never charged individually
-- (lab_service::create_order_with only charges a standalone test when it is
-- NOT ordered via a profile_id, so price_paise=0 here only matters if staff
-- ever order one of these components outside its profile).
--
-- Reference ranges below are commonly used adult values compiled from
-- standard hematology/clinical-chemistry references (Dacie and Lewis
-- Practical Haematology; Harrison's Principles of Internal Medicine) as a
-- starting point only. They are NOT age-split for pediatric patients (e.g.
-- ANC is physiologically lower in neonates/infants than the adult range used
-- here) and have NOT been signed off by this hospital's medical director.
-- Flag for medical-director review before relying on the flagged/abnormal
-- badges these ranges drive.
--
-- Code collisions with the IDC import (071_idc_lab_tests.sql, 432 referral
-- tests): that catalogue already defines ANC, ALC, AMC, GGT, TP, ALB and BUN
-- as standalone external (referral) tests with no formula. INSERT OR IGNORE
-- would silently no-op against those rows, leaving the intended in-house
-- calculated/bundled version missing. To avoid mutating an externally
-- sourced catalogue row (and to keep this migration purely additive), the
-- new in-house components use distinct codes instead: ANC_CBC, ALC_CBC,
-- AMC_CBC (CBC absolute counts), GGT_LFT, TP_LFT, ALB_LFT (LFT panel
-- members), BUN_CALC (RFT's urea-derived estimate). The original IDC-sourced
-- ANC/ALC/AMC/GGT/TP/ALB/BUN rows are untouched and still orderable as
-- external referral tests. Plateletcrit is coded PCT_PLT, not PCT, as a
-- precaution against the clinical abbreviation for Procalcitonin.
CREATE TEMP TABLE _seed072_pre AS SELECT code FROM lab_tests WHERE code IS NOT NULL;

-- ===== Part A: CBC differential, absolute counts, RDW/MPV/PDW/PCT =====
INSERT OR IGNORE INTO lab_tests (code, name, category, sample_type, price_paise, unit, result_type, formula) VALUES ('NEUT_PCT', 'Neutrophils', 'hematology', 'blood', 0, '%', 'numeric', NULL);
INSERT OR IGNORE INTO lab_tests (code, name, category, sample_type, price_paise, unit, result_type, formula) VALUES ('LYMPH_PCT', 'Lymphocytes', 'hematology', 'blood', 0, '%', 'numeric', NULL);
INSERT OR IGNORE INTO lab_tests (code, name, category, sample_type, price_paise, unit, result_type, formula) VALUES ('MONO_PCT', 'Monocytes', 'hematology', 'blood', 0, '%', 'numeric', NULL);
INSERT OR IGNORE INTO lab_tests (code, name, category, sample_type, price_paise, unit, result_type, formula) VALUES ('EOS_PCT', 'Eosinophils', 'hematology', 'blood', 0, '%', 'numeric', NULL);
INSERT OR IGNORE INTO lab_tests (code, name, category, sample_type, price_paise, unit, result_type, formula) VALUES ('BASO_PCT', 'Basophils', 'hematology', 'blood', 0, '%', 'numeric', NULL);
INSERT OR IGNORE INTO lab_tests (code, name, category, sample_type, price_paise, unit, result_type, formula) VALUES ('ANC_CBC', 'Absolute Neutrophil Count', 'hematology', 'blood', 0, '/µL', 'numeric', '({{WBC}} * {{NEUT_PCT}}) / 100');
INSERT OR IGNORE INTO lab_tests (code, name, category, sample_type, price_paise, unit, result_type, formula) VALUES ('ALC_CBC', 'Absolute Lymphocyte Count', 'hematology', 'blood', 0, '/µL', 'numeric', '({{WBC}} * {{LYMPH_PCT}}) / 100');
INSERT OR IGNORE INTO lab_tests (code, name, category, sample_type, price_paise, unit, result_type, formula) VALUES ('AMC_CBC', 'Absolute Monocyte Count', 'hematology', 'blood', 0, '/µL', 'numeric', '({{WBC}} * {{MONO_PCT}}) / 100');
INSERT OR IGNORE INTO lab_tests (code, name, category, sample_type, price_paise, unit, result_type, formula) VALUES ('AEC', 'Absolute Eosinophil Count', 'hematology', 'blood', 0, '/µL', 'numeric', '({{WBC}} * {{EOS_PCT}}) / 100');
INSERT OR IGNORE INTO lab_tests (code, name, category, sample_type, price_paise, unit, result_type, formula) VALUES ('ABC', 'Absolute Basophil Count', 'hematology', 'blood', 0, '/µL', 'numeric', '({{WBC}} * {{BASO_PCT}}) / 100');
INSERT OR IGNORE INTO lab_tests (code, name, category, sample_type, price_paise, unit, result_type, formula) VALUES ('RDW_CV', 'RDW-CV', 'hematology', 'blood', 0, '%', 'numeric', NULL);
INSERT OR IGNORE INTO lab_tests (code, name, category, sample_type, price_paise, unit, result_type, formula) VALUES ('MPV', 'Mean Platelet Volume', 'hematology', 'blood', 0, 'fL', 'numeric', NULL);
INSERT OR IGNORE INTO lab_tests (code, name, category, sample_type, price_paise, unit, result_type, formula) VALUES ('PDW', 'Platelet Distribution Width', 'hematology', 'blood', 0, 'fL', 'numeric', NULL);
INSERT OR IGNORE INTO lab_tests (code, name, category, sample_type, price_paise, unit, result_type, formula) VALUES ('PCT_PLT', 'Plateletcrit', 'hematology', 'blood', 0, '%', 'numeric', NULL);

INSERT INTO lab_reference_ranges (lab_test_id, gender, age_min_months, age_max_months, min_value, max_value, text_range, unit, sort_order) SELECT id, NULL, NULL, NULL, 40, 75, NULL, '%', 0 FROM lab_tests WHERE code = 'NEUT_PCT' AND code NOT IN (SELECT code FROM _seed072_pre);
INSERT INTO lab_reference_ranges (lab_test_id, gender, age_min_months, age_max_months, min_value, max_value, text_range, unit, sort_order) SELECT id, NULL, NULL, NULL, 20, 45, NULL, '%', 0 FROM lab_tests WHERE code = 'LYMPH_PCT' AND code NOT IN (SELECT code FROM _seed072_pre);
INSERT INTO lab_reference_ranges (lab_test_id, gender, age_min_months, age_max_months, min_value, max_value, text_range, unit, sort_order) SELECT id, NULL, NULL, NULL, 2, 10, NULL, '%', 0 FROM lab_tests WHERE code = 'MONO_PCT' AND code NOT IN (SELECT code FROM _seed072_pre);
INSERT INTO lab_reference_ranges (lab_test_id, gender, age_min_months, age_max_months, min_value, max_value, text_range, unit, sort_order) SELECT id, NULL, NULL, NULL, 1, 6, NULL, '%', 0 FROM lab_tests WHERE code = 'EOS_PCT' AND code NOT IN (SELECT code FROM _seed072_pre);
INSERT INTO lab_reference_ranges (lab_test_id, gender, age_min_months, age_max_months, min_value, max_value, text_range, unit, sort_order) SELECT id, NULL, NULL, NULL, 0, 2, NULL, '%', 0 FROM lab_tests WHERE code = 'BASO_PCT' AND code NOT IN (SELECT code FROM _seed072_pre);
INSERT INTO lab_reference_ranges (lab_test_id, gender, age_min_months, age_max_months, min_value, max_value, text_range, unit, sort_order) SELECT id, NULL, NULL, NULL, 2000, 7500, NULL, '/µL', 0 FROM lab_tests WHERE code = 'ANC_CBC' AND code NOT IN (SELECT code FROM _seed072_pre);
INSERT INTO lab_reference_ranges (lab_test_id, gender, age_min_months, age_max_months, min_value, max_value, text_range, unit, sort_order) SELECT id, NULL, NULL, NULL, 1000, 4000, NULL, '/µL', 0 FROM lab_tests WHERE code = 'ALC_CBC' AND code NOT IN (SELECT code FROM _seed072_pre);
INSERT INTO lab_reference_ranges (lab_test_id, gender, age_min_months, age_max_months, min_value, max_value, text_range, unit, sort_order) SELECT id, NULL, NULL, NULL, 200, 1000, NULL, '/µL', 0 FROM lab_tests WHERE code = 'AMC_CBC' AND code NOT IN (SELECT code FROM _seed072_pre);
INSERT INTO lab_reference_ranges (lab_test_id, gender, age_min_months, age_max_months, min_value, max_value, text_range, unit, sort_order) SELECT id, NULL, NULL, NULL, 20, 500, NULL, '/µL', 0 FROM lab_tests WHERE code = 'AEC' AND code NOT IN (SELECT code FROM _seed072_pre);
INSERT INTO lab_reference_ranges (lab_test_id, gender, age_min_months, age_max_months, min_value, max_value, text_range, unit, sort_order) SELECT id, NULL, NULL, NULL, 20, 100, NULL, '/µL', 0 FROM lab_tests WHERE code = 'ABC' AND code NOT IN (SELECT code FROM _seed072_pre);
INSERT INTO lab_reference_ranges (lab_test_id, gender, age_min_months, age_max_months, min_value, max_value, text_range, unit, sort_order) SELECT id, NULL, NULL, NULL, 11.5, 14.5, NULL, '%', 0 FROM lab_tests WHERE code = 'RDW_CV' AND code NOT IN (SELECT code FROM _seed072_pre);
INSERT INTO lab_reference_ranges (lab_test_id, gender, age_min_months, age_max_months, min_value, max_value, text_range, unit, sort_order) SELECT id, NULL, NULL, NULL, 7.5, 11.5, NULL, 'fL', 0 FROM lab_tests WHERE code = 'MPV' AND code NOT IN (SELECT code FROM _seed072_pre);
INSERT INTO lab_reference_ranges (lab_test_id, gender, age_min_months, age_max_months, min_value, max_value, text_range, unit, sort_order) SELECT id, NULL, NULL, NULL, 9, 17, NULL, 'fL', 0 FROM lab_tests WHERE code = 'PDW' AND code NOT IN (SELECT code FROM _seed072_pre);
INSERT INTO lab_reference_ranges (lab_test_id, gender, age_min_months, age_max_months, min_value, max_value, text_range, unit, sort_order) SELECT id, NULL, NULL, NULL, 0.15, 0.40, NULL, '%', 0 FROM lab_tests WHERE code = 'PCT_PLT' AND code NOT IN (SELECT code FROM _seed072_pre);

-- Add every new component to the CBC profile. Existing members (HGB, HCT,
-- RBC, WBC, PLT, MCV, MCH, MCHC) are untouched by INSERT OR IGNORE.
INSERT OR IGNORE INTO lab_profile_items (profile_id, lab_test_id)
  SELECT p.id, t.id FROM lab_profiles p, lab_tests t
  WHERE p.code = 'CBC'
    AND t.code IN ('NEUT_PCT','LYMPH_PCT','MONO_PCT','EOS_PCT','BASO_PCT','ANC_CBC','ALC_CBC','AMC_CBC','AEC','ABC','RDW_CV','MPV','PDW','PCT_PLT');

-- Same EDTA tube as the other CBC components (vial_type_id 1 = EDTA, seeded
-- in 001_initial/vial migrations); collection sums by MAX per vial type
-- across a profile's tests, not by SUM, so this does not inflate the draw.
INSERT OR IGNORE INTO lab_test_vials (lab_test_id, vial_type_id, volume_ml, quantity)
  SELECT t.id, 1, 3.0, 1 FROM lab_tests t
  WHERE t.code IN ('NEUT_PCT','LYMPH_PCT','MONO_PCT','EOS_PCT','BASO_PCT','ANC_CBC','ALC_CBC','AMC_CBC','AEC','ABC','RDW_CV','MPV','PDW','PCT_PLT');

-- ===== Part B: complete LFT, RFT, Lipid; add a Urine C/E profile =====
-- LFT: direct/indirect bilirubin, GGT, total protein/albumin/globulin, A/G ratio.
INSERT OR IGNORE INTO lab_tests (code, name, category, sample_type, price_paise, unit, result_type, formula) VALUES ('DBIL', 'Direct Bilirubin', 'biochemistry', 'blood', 0, 'mg/dL', 'numeric', NULL);
INSERT OR IGNORE INTO lab_tests (code, name, category, sample_type, price_paise, unit, result_type, formula) VALUES ('IBIL', 'Indirect Bilirubin', 'biochemistry', 'blood', 0, 'mg/dL', 'numeric', '{{TBIL}} - {{DBIL}}');
INSERT OR IGNORE INTO lab_tests (code, name, category, sample_type, price_paise, unit, result_type, formula) VALUES ('GGT_LFT', 'Gamma GT', 'biochemistry', 'blood', 0, 'U/L', 'numeric', NULL);
INSERT OR IGNORE INTO lab_tests (code, name, category, sample_type, price_paise, unit, result_type, formula) VALUES ('TP_LFT', 'Total Protein', 'biochemistry', 'blood', 0, 'g/dL', 'numeric', NULL);
INSERT OR IGNORE INTO lab_tests (code, name, category, sample_type, price_paise, unit, result_type, formula) VALUES ('ALB_LFT', 'Serum Albumin', 'biochemistry', 'blood', 0, 'g/dL', 'numeric', NULL);
INSERT OR IGNORE INTO lab_tests (code, name, category, sample_type, price_paise, unit, result_type, formula) VALUES ('GLOB', 'Serum Globulin', 'biochemistry', 'blood', 0, 'g/dL', 'numeric', '{{TP_LFT}} - {{ALB_LFT}}');
INSERT OR IGNORE INTO lab_tests (code, name, category, sample_type, price_paise, unit, result_type, formula) VALUES ('AG_RATIO', 'A/G Ratio', 'biochemistry', 'blood', 0, NULL, 'numeric', '{{ALB_LFT}} / {{GLOB}}');

INSERT INTO lab_reference_ranges (lab_test_id, gender, age_min_months, age_max_months, min_value, max_value, text_range, unit, sort_order) SELECT id, NULL, NULL, NULL, 0.0, 0.3, NULL, 'mg/dL', 0 FROM lab_tests WHERE code = 'DBIL' AND code NOT IN (SELECT code FROM _seed072_pre);
INSERT INTO lab_reference_ranges (lab_test_id, gender, age_min_months, age_max_months, min_value, max_value, text_range, unit, sort_order) SELECT id, NULL, NULL, NULL, 0.2, 0.9, NULL, 'mg/dL', 0 FROM lab_tests WHERE code = 'IBIL' AND code NOT IN (SELECT code FROM _seed072_pre);
INSERT INTO lab_reference_ranges (lab_test_id, gender, age_min_months, age_max_months, min_value, max_value, text_range, unit, sort_order) SELECT id, 'male', NULL, NULL, 8, 61, NULL, 'U/L', 0 FROM lab_tests WHERE code = 'GGT_LFT' AND code NOT IN (SELECT code FROM _seed072_pre);
INSERT INTO lab_reference_ranges (lab_test_id, gender, age_min_months, age_max_months, min_value, max_value, text_range, unit, sort_order) SELECT id, 'female', NULL, NULL, 5, 36, NULL, 'U/L', 1 FROM lab_tests WHERE code = 'GGT_LFT' AND code NOT IN (SELECT code FROM _seed072_pre);
INSERT INTO lab_reference_ranges (lab_test_id, gender, age_min_months, age_max_months, min_value, max_value, text_range, unit, sort_order) SELECT id, NULL, NULL, NULL, 6.0, 8.3, NULL, 'g/dL', 0 FROM lab_tests WHERE code = 'TP_LFT' AND code NOT IN (SELECT code FROM _seed072_pre);
INSERT INTO lab_reference_ranges (lab_test_id, gender, age_min_months, age_max_months, min_value, max_value, text_range, unit, sort_order) SELECT id, NULL, NULL, NULL, 3.5, 5.0, NULL, 'g/dL', 0 FROM lab_tests WHERE code = 'ALB_LFT' AND code NOT IN (SELECT code FROM _seed072_pre);
INSERT INTO lab_reference_ranges (lab_test_id, gender, age_min_months, age_max_months, min_value, max_value, text_range, unit, sort_order) SELECT id, NULL, NULL, NULL, 2.0, 3.5, NULL, 'g/dL', 0 FROM lab_tests WHERE code = 'GLOB' AND code NOT IN (SELECT code FROM _seed072_pre);
INSERT INTO lab_reference_ranges (lab_test_id, gender, age_min_months, age_max_months, min_value, max_value, text_range, unit, sort_order) SELECT id, NULL, NULL, NULL, 1.1, 2.5, NULL, NULL, 0 FROM lab_tests WHERE code = 'AG_RATIO' AND code NOT IN (SELECT code FROM _seed072_pre);

INSERT OR IGNORE INTO lab_profile_items (profile_id, lab_test_id)
  SELECT p.id, t.id FROM lab_profiles p, lab_tests t
  WHERE p.code = 'LFT' AND t.code IN ('DBIL','IBIL','GGT_LFT','TP_LFT','ALB_LFT','GLOB','AG_RATIO');

-- RFT: chloride, bicarbonate, BUN (calculated from UREA).
INSERT OR IGNORE INTO lab_tests (code, name, category, sample_type, price_paise, unit, result_type, formula) VALUES ('CL', 'Serum Chloride', 'biochemistry', 'blood', 0, 'mmol/L', 'numeric', NULL);
INSERT OR IGNORE INTO lab_tests (code, name, category, sample_type, price_paise, unit, result_type, formula) VALUES ('HCO3', 'Serum Bicarbonate', 'biochemistry', 'blood', 0, 'mmol/L', 'numeric', NULL);
INSERT OR IGNORE INTO lab_tests (code, name, category, sample_type, price_paise, unit, result_type, formula) VALUES ('BUN_CALC', 'Blood Urea Nitrogen', 'biochemistry', 'blood', 0, 'mg/dL', 'numeric', '{{UREA}} * 0.467');

INSERT INTO lab_reference_ranges (lab_test_id, gender, age_min_months, age_max_months, min_value, max_value, text_range, unit, sort_order) SELECT id, NULL, NULL, NULL, 98, 107, NULL, 'mmol/L', 0 FROM lab_tests WHERE code = 'CL' AND code NOT IN (SELECT code FROM _seed072_pre);
INSERT INTO lab_reference_ranges (lab_test_id, gender, age_min_months, age_max_months, min_value, max_value, text_range, unit, sort_order) SELECT id, NULL, NULL, NULL, 22, 29, NULL, 'mmol/L', 0 FROM lab_tests WHERE code = 'HCO3' AND code NOT IN (SELECT code FROM _seed072_pre);
INSERT INTO lab_reference_ranges (lab_test_id, gender, age_min_months, age_max_months, min_value, max_value, text_range, unit, sort_order) SELECT id, NULL, NULL, NULL, 7, 20, NULL, 'mg/dL', 0 FROM lab_tests WHERE code = 'BUN_CALC' AND code NOT IN (SELECT code FROM _seed072_pre);

INSERT OR IGNORE INTO lab_profile_items (profile_id, lab_test_id)
  SELECT p.id, t.id FROM lab_profiles p, lab_tests t
  WHERE p.code = 'RFT' AND t.code IN ('CL','HCO3','BUN_CALC');

-- Lipid: Total/HDL and LDL/HDL ratios (both calculated).
INSERT OR IGNORE INTO lab_tests (code, name, category, sample_type, price_paise, unit, result_type, formula) VALUES ('TC_HDL_RATIO', 'Total/HDL Ratio', 'biochemistry', 'blood', 0, NULL, 'numeric', '{{CHOL}} / {{HDL}}');
INSERT OR IGNORE INTO lab_tests (code, name, category, sample_type, price_paise, unit, result_type, formula) VALUES ('LDL_HDL_RATIO', 'LDL/HDL Ratio', 'biochemistry', 'blood', 0, NULL, 'numeric', '{{LDL}} / {{HDL}}');

INSERT INTO lab_reference_ranges (lab_test_id, gender, age_min_months, age_max_months, min_value, max_value, text_range, unit, sort_order) SELECT id, NULL, NULL, NULL, NULL, 5.0, NULL, NULL, 0 FROM lab_tests WHERE code = 'TC_HDL_RATIO' AND code NOT IN (SELECT code FROM _seed072_pre);
INSERT INTO lab_reference_ranges (lab_test_id, gender, age_min_months, age_max_months, min_value, max_value, text_range, unit, sort_order) SELECT id, NULL, NULL, NULL, NULL, 3.5, NULL, NULL, 0 FROM lab_tests WHERE code = 'LDL_HDL_RATIO' AND code NOT IN (SELECT code FROM _seed072_pre);

INSERT OR IGNORE INTO lab_profile_items (profile_id, lab_test_id)
  SELECT p.id, t.id FROM lab_profiles p, lab_tests t
  WHERE p.code = 'LIPID' AND t.code IN ('TC_HDL_RATIO','LDL_HDL_RATIO');

-- TFT: TSH/T3/T4 were already complete (verified in Step 0). FT3/FT4 are
-- NOT added here — nothing in this database signals the hospital runs free
-- hormone assays in-house; an admin can add them later if that changes.

-- DIAB: FBS/RBS/HbA1c were already complete (verified in Step 0). No change.

-- Urine Complete Examination: reuses the 4 existing URINE-* dipstick tests
-- instead of duplicating them, and adds the rest. Uses the exact profile
-- code and name (`URINE-CE` / "Urine Complete Examination") that
-- lab_catalog_repo::run_seed already creates when an admin clicks "Seed
-- common tests" (services/lab_catalog.rs::seed_common), on purpose: both
-- `lab_profiles.name` and `.code` are unique-indexed, so whichever of the
-- two runs first wins the row and the other's OR IGNORE insert is a no-op —
-- no duplicate "Urine Complete Examination" profile either way.
INSERT OR IGNORE INTO lab_tests (code, name, category, sample_type, price_paise, unit, result_type, formula) VALUES ('URINE_COLOR', 'Colour', 'urinalysis', 'urine', 0, NULL, 'text', NULL);
INSERT OR IGNORE INTO lab_tests (code, name, category, sample_type, price_paise, unit, result_type, formula) VALUES ('URINE_APP', 'Appearance', 'urinalysis', 'urine', 0, NULL, 'text', NULL);
INSERT OR IGNORE INTO lab_tests (code, name, category, sample_type, price_paise, unit, result_type, formula) VALUES ('URINE_PH', 'pH', 'urinalysis', 'urine', 0, NULL, 'numeric', NULL);
INSERT OR IGNORE INTO lab_tests (code, name, category, sample_type, price_paise, unit, result_type, formula) VALUES ('URINE_SG', 'Specific Gravity', 'urinalysis', 'urine', 0, NULL, 'numeric', NULL);
INSERT OR IGNORE INTO lab_tests (code, name, category, sample_type, price_paise, unit, result_type, formula) VALUES ('URINE_KETONES', 'Ketones', 'urinalysis', 'urine', 0, NULL, 'text', NULL);
INSERT OR IGNORE INTO lab_tests (code, name, category, sample_type, price_paise, unit, result_type, formula) VALUES ('URINE_BLOOD', 'Blood', 'urinalysis', 'urine', 0, NULL, 'text', NULL);
INSERT OR IGNORE INTO lab_tests (code, name, category, sample_type, price_paise, unit, result_type, formula) VALUES ('URINE_BILI', 'Bilirubin', 'urinalysis', 'urine', 0, NULL, 'text', NULL);
INSERT OR IGNORE INTO lab_tests (code, name, category, sample_type, price_paise, unit, result_type, formula) VALUES ('URINE_UROBIL', 'Urobilinogen', 'urinalysis', 'urine', 0, NULL, 'text', NULL);
INSERT OR IGNORE INTO lab_tests (code, name, category, sample_type, price_paise, unit, result_type, formula) VALUES ('URINE_NITRITE', 'Nitrite', 'urinalysis', 'urine', 0, NULL, 'text', NULL);
INSERT OR IGNORE INTO lab_tests (code, name, category, sample_type, price_paise, unit, result_type, formula) VALUES ('URINE_LEUK', 'Leukocyte Esterase', 'urinalysis', 'urine', 0, NULL, 'text', NULL);
INSERT OR IGNORE INTO lab_tests (code, name, category, sample_type, price_paise, unit, result_type, formula) VALUES ('URINE_EPITH', 'Epithelial Cells', 'urinalysis', 'urine', 0, '/hpf', 'text', NULL);
INSERT OR IGNORE INTO lab_tests (code, name, category, sample_type, price_paise, unit, result_type, formula) VALUES ('URINE_CASTS', 'Casts', 'urinalysis', 'urine', 0, '/lpf', 'text', NULL);
INSERT OR IGNORE INTO lab_tests (code, name, category, sample_type, price_paise, unit, result_type, formula) VALUES ('URINE_CRYSTALS', 'Crystals', 'urinalysis', 'urine', 0, NULL, 'text', NULL);
INSERT OR IGNORE INTO lab_tests (code, name, category, sample_type, price_paise, unit, result_type, formula) VALUES ('URINE_BACTERIA', 'Bacteria', 'urinalysis', 'urine', 0, NULL, 'text', NULL);

INSERT INTO lab_reference_ranges (lab_test_id, gender, age_min_months, age_max_months, min_value, max_value, text_range, unit, sort_order) SELECT id, NULL, NULL, NULL, NULL, NULL, 'Pale Yellow|Yellow|Dark Yellow|Amber|Red|Brown', NULL, 0 FROM lab_tests WHERE code = 'URINE_COLOR' AND code NOT IN (SELECT code FROM _seed072_pre);
INSERT INTO lab_reference_ranges (lab_test_id, gender, age_min_months, age_max_months, min_value, max_value, text_range, unit, sort_order) SELECT id, NULL, NULL, NULL, NULL, NULL, 'Clear|Slightly Hazy|Hazy|Turbid', NULL, 0 FROM lab_tests WHERE code = 'URINE_APP' AND code NOT IN (SELECT code FROM _seed072_pre);
INSERT INTO lab_reference_ranges (lab_test_id, gender, age_min_months, age_max_months, min_value, max_value, text_range, unit, sort_order) SELECT id, NULL, NULL, NULL, 4.5, 8.0, NULL, NULL, 0 FROM lab_tests WHERE code = 'URINE_PH' AND code NOT IN (SELECT code FROM _seed072_pre);
INSERT INTO lab_reference_ranges (lab_test_id, gender, age_min_months, age_max_months, min_value, max_value, text_range, unit, sort_order) SELECT id, NULL, NULL, NULL, 1.005, 1.030, NULL, NULL, 0 FROM lab_tests WHERE code = 'URINE_SG' AND code NOT IN (SELECT code FROM _seed072_pre);
INSERT INTO lab_reference_ranges (lab_test_id, gender, age_min_months, age_max_months, min_value, max_value, text_range, unit, sort_order) SELECT id, NULL, NULL, NULL, NULL, NULL, 'Negative|Trace|1+|2+|3+', NULL, 0 FROM lab_tests WHERE code = 'URINE_KETONES' AND code NOT IN (SELECT code FROM _seed072_pre);
INSERT INTO lab_reference_ranges (lab_test_id, gender, age_min_months, age_max_months, min_value, max_value, text_range, unit, sort_order) SELECT id, NULL, NULL, NULL, NULL, NULL, 'Negative|Trace|1+|2+|3+', NULL, 0 FROM lab_tests WHERE code = 'URINE_BLOOD' AND code NOT IN (SELECT code FROM _seed072_pre);
INSERT INTO lab_reference_ranges (lab_test_id, gender, age_min_months, age_max_months, min_value, max_value, text_range, unit, sort_order) SELECT id, NULL, NULL, NULL, NULL, NULL, 'Negative|Positive', NULL, 0 FROM lab_tests WHERE code = 'URINE_BILI' AND code NOT IN (SELECT code FROM _seed072_pre);
INSERT INTO lab_reference_ranges (lab_test_id, gender, age_min_months, age_max_months, min_value, max_value, text_range, unit, sort_order) SELECT id, NULL, NULL, NULL, NULL, NULL, 'Normal|Increased', NULL, 0 FROM lab_tests WHERE code = 'URINE_UROBIL' AND code NOT IN (SELECT code FROM _seed072_pre);
INSERT INTO lab_reference_ranges (lab_test_id, gender, age_min_months, age_max_months, min_value, max_value, text_range, unit, sort_order) SELECT id, NULL, NULL, NULL, NULL, NULL, 'Negative|Positive', NULL, 0 FROM lab_tests WHERE code = 'URINE_NITRITE' AND code NOT IN (SELECT code FROM _seed072_pre);
INSERT INTO lab_reference_ranges (lab_test_id, gender, age_min_months, age_max_months, min_value, max_value, text_range, unit, sort_order) SELECT id, NULL, NULL, NULL, NULL, NULL, 'Negative|Trace|1+|2+|3+', NULL, 0 FROM lab_tests WHERE code = 'URINE_LEUK' AND code NOT IN (SELECT code FROM _seed072_pre);
INSERT INTO lab_reference_ranges (lab_test_id, gender, age_min_months, age_max_months, min_value, max_value, text_range, unit, sort_order) SELECT id, NULL, NULL, NULL, NULL, NULL, '0-5/hpf|5-10|>10', '/hpf', 0 FROM lab_tests WHERE code = 'URINE_EPITH' AND code NOT IN (SELECT code FROM _seed072_pre);
INSERT INTO lab_reference_ranges (lab_test_id, gender, age_min_months, age_max_months, min_value, max_value, text_range, unit, sort_order) SELECT id, NULL, NULL, NULL, NULL, NULL, 'Nil|Occasional Hyaline Cast|Granular Casts Present', '/lpf', 0 FROM lab_tests WHERE code = 'URINE_CASTS' AND code NOT IN (SELECT code FROM _seed072_pre);
INSERT INTO lab_reference_ranges (lab_test_id, gender, age_min_months, age_max_months, min_value, max_value, text_range, unit, sort_order) SELECT id, NULL, NULL, NULL, NULL, NULL, 'Nil|Occasional|Present', NULL, 0 FROM lab_tests WHERE code = 'URINE_CRYSTALS' AND code NOT IN (SELECT code FROM _seed072_pre);
INSERT INTO lab_reference_ranges (lab_test_id, gender, age_min_months, age_max_months, min_value, max_value, text_range, unit, sort_order) SELECT id, NULL, NULL, NULL, NULL, NULL, 'Nil|Few|Many', NULL, 0 FROM lab_tests WHERE code = 'URINE_BACTERIA' AND code NOT IN (SELECT code FROM _seed072_pre);

INSERT OR IGNORE INTO lab_profiles (code, name, category, sample_type, price_paise) VALUES ('URINE-CE', 'Urine Complete Examination', 'urinalysis', 'urine', 50000);
INSERT OR IGNORE INTO lab_profile_items (profile_id, lab_test_id)
  SELECT p.id, t.id FROM lab_profiles p, lab_tests t
  WHERE p.code = 'URINE-CE'
    AND t.code IN ('URINE_COLOR','URINE_APP','URINE_PH','URINE_SG','URINE-PROT','URINE-GLU','URINE_KETONES',
                    'URINE_BLOOD','URINE_BILI','URINE_UROBIL','URINE_NITRITE','URINE_LEUK',
                    'URINE-WBC','URINE-RBC','URINE_EPITH','URINE_CASTS','URINE_CRYSTALS','URINE_BACTERIA');

DROP TABLE _seed072_pre;

-- ===== Part C: manual override for calculated lab results =====
-- Simpler approach per spec: no allow/disallow flag on lab_tests (every
-- calculated test stays overridable); the service layer gates it with a
-- reason (>= 10 chars) and an audit row, not a schema switch per test.
ALTER TABLE lab_order_items ADD COLUMN manual_override_reason TEXT;
ALTER TABLE lab_order_items ADD COLUMN manual_override_by INTEGER REFERENCES users(id);
ALTER TABLE lab_order_items ADD COLUMN manual_override_at TEXT;
