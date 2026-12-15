-- Migration 066: premium prescription + lab report content
ALTER TABLE consultations ADD COLUMN red_flags TEXT;
ALTER TABLE common_drugs ADD COLUMN indication TEXT;
ALTER TABLE lab_tests ADD COLUMN method TEXT;
ALTER TABLE lab_reference_ranges ADD COLUMN critical_low REAL;
ALTER TABLE lab_reference_ranges ADD COLUMN critical_high REAL;

INSERT OR IGNORE INTO settings (key, value) VALUES
  ('prescription.valid_days', '30'),
  ('prescription.default_red_flag_text',
   'If symptoms worsen or you develop difficulty breathing, chest pain, or high fever, return to hospital immediately.'),
  ('lab.delta_check_percent', '20'),
  ('lab.delta_check_min_tests', '["CREAT","HGB","K"]'),
  ('lab.accreditation_text', ''),
  ('lab.report_footer_extra', '');

-- Seed indication for the drugs 056 already gave default_instructions to
-- (join on name; UPDATE does nothing for rows that don't match).
-- Clinical content: NOT yet reviewed by a medical director. Review before go-live.

-- Analgesic / antipyretic
UPDATE common_drugs SET indication = 'Fever / pain' WHERE name IN ('Panadol','Calpol') AND indication IS NULL;

-- NSAIDs
UPDATE common_drugs SET indication = 'Pain / inflammation' WHERE name IN ('Brufen','Nurofen','Voltral','Diclofenac') AND indication IS NULL;
UPDATE common_drugs SET indication = 'Pain / period pain' WHERE name IN ('Ponstan','Mefenamic acid') AND indication IS NULL;

-- Antibiotics (beta-lactam, fluoroquinolone, macrolide, tetracycline, sulfonamide)
UPDATE common_drugs SET indication = 'Bacterial infection' WHERE name IN ('Augmentin','Amoxil') AND indication IS NULL;
UPDATE common_drugs SET indication = 'Bacterial infection' WHERE name IN ('Ciproxin','Ciprofloxacin') AND indication IS NULL;
UPDATE common_drugs SET indication = 'Bacterial infection' WHERE name IN ('Azithromycin','Azomax','Klaricid') AND indication IS NULL;
UPDATE common_drugs SET indication = 'Bacterial infection' WHERE name IN ('Vibramycin','Doxycycline','Tetracycline') AND indication IS NULL;
UPDATE common_drugs SET indication = 'Bacterial infection' WHERE name IN ('Septran','Co-trimoxazole') AND indication IS NULL;
UPDATE common_drugs SET indication = 'Bacterial / parasitic infection' WHERE name IN ('Flagyl','Metronidazole') AND indication IS NULL;

-- Proton pump inhibitors
UPDATE common_drugs SET indication = 'Acidity / stomach ulcer' WHERE name IN ('Risek','Omeprazole','Losec') AND indication IS NULL;

-- Anticoagulant
UPDATE common_drugs SET indication = 'Blood clot prevention (anticoagulant)' WHERE name IN ('Warfarin','Coumadin') AND indication IS NULL;

-- Retinoid
UPDATE common_drugs SET indication = 'Severe acne' WHERE name IN ('Isotretinoin','Roaccutane','Accutane') AND indication IS NULL;

-- Prostaglandin analogue
UPDATE common_drugs SET indication = 'Stomach ulcer prevention / obstetric use' WHERE name IN ('Misoprostol','Cytotec') AND indication IS NULL;

-- Statins
UPDATE common_drugs SET indication = 'Cholesterol' WHERE name IN ('Atorva','Atorvastatin','Zocor','Simvastatin') AND indication IS NULL;

-- ACE inhibitors
UPDATE common_drugs SET indication = 'Blood pressure / heart failure' WHERE name IN ('Capoten','Enalapril','Enalapril maleate') AND indication IS NULL;
