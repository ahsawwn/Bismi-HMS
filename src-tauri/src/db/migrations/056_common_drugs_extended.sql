-- Migration 056: Extend common_drugs with prefill and pregnancy safety fields
-- Adds default dosage, frequency, duration, instructions, preferred brand, and pregnancy safety

ALTER TABLE common_drugs ADD COLUMN default_dosage TEXT;        -- '1-0-1', '500mg TID'
ALTER TABLE common_drugs ADD COLUMN default_frequency TEXT;     -- 'twice daily', 'after meals'
ALTER TABLE common_drugs ADD COLUMN default_duration_days INTEGER;
ALTER TABLE common_drugs ADD COLUMN default_instructions TEXT;  -- 'Take after meals. Complete full course.'
ALTER TABLE common_drugs ADD COLUMN is_preferred INTEGER DEFAULT 0;  -- preferred brand for generic
ALTER TABLE common_drugs ADD COLUMN pregnancy_safe TEXT DEFAULT 'unknown'
  CHECK (pregnancy_safe IN ('safe','caution','avoid','unknown'));

-- Index for searching by generic name and preferred status
CREATE INDEX idx_common_drugs_generic ON common_drugs(generic_name, is_preferred DESC, name);

-- Update existing seeded drugs with default prefill values
-- Paracetamol/brand
UPDATE common_drugs SET 
  default_dosage='1-0-1', 
  default_frequency='after meals', 
  default_duration_days=5, 
  default_instructions='Complete full course.', 
  is_preferred=1, 
  pregnancy_safe='safe'
WHERE name IN ('Panadol', 'Calpol');

-- Ibuprofen/brand
UPDATE common_drugs SET 
  default_dosage='1-0-1', 
  default_frequency='after meals', 
  default_duration_days=5, 
  default_instructions='Take with food.', 
  is_preferred=1, 
  pregnancy_safe='caution'
WHERE name IN ('Brufen', 'Nurofen');

-- Amoxicillin/brand
UPDATE common_drugs SET 
  default_dosage='1-0-1', 
  default_frequency='after meals', 
  default_duration_days=7, 
  default_instructions='Complete full course even if feeling better.', 
  is_preferred=1, 
  pregnancy_safe='safe'
WHERE name IN ('Augmentin', 'Amoxil');

-- Proton pump inhibitor
UPDATE common_drugs SET 
  default_dosage='1-0-0', 
  default_frequency='before breakfast', 
  default_duration_days=14, 
  default_instructions='Take 30 min before food.', 
  is_preferred=1, 
  pregnancy_safe='caution'
WHERE name IN ('Risek', 'Omeprazole', 'Losec');

-- Fluoroquinolone
UPDATE common_drugs SET 
  default_dosage='1-0-0', 
  default_frequency='once daily', 
  default_duration_days=5, 
  default_instructions='Take in morning.', 
  is_preferred=1, 
  pregnancy_safe='caution'
WHERE name IN ('Ciproxin', 'Ciprofloxacin');

-- Macrolide antibiotic
UPDATE common_drugs SET 
  default_dosage='1-0-1', 
  default_frequency='twice daily', 
  default_duration_days=5, 
  default_instructions='Complete full course.', 
  is_preferred=1, 
  pregnancy_safe='caution'
WHERE name IN ('Azithromycin', 'Azomax', 'Klaricid');

-- NSAID - mefenamic acid
UPDATE common_drugs SET 
  default_dosage='1-0-1', 
  default_frequency='after meals', 
  default_duration_days=3, 
  default_instructions='Take with food after meals.', 
  is_preferred=1, 
  pregnancy_safe='caution'
WHERE name IN ('Ponstan', 'Mefenamic acid');

-- Diclofenac
UPDATE common_drugs SET 
  default_dosage='1-0-1', 
  default_frequency='after meals', 
  default_duration_days=5, 
  default_instructions='Take with food.', 
  is_preferred=1, 
  pregnancy_safe='caution'
WHERE name IN ('Voltral', 'Diclofenac');

-- Metronidazole
UPDATE common_drugs SET 
  default_dosage='1-0-1', 
  default_frequency='after meals', 
  default_duration_days=5, 
  default_instructions='Complete full course.', 
  is_preferred=1, 
  pregnancy_safe='caution'
WHERE name IN ('Flagyl', 'Metronidazole');

-- Doxycycline - contraindicated in pregnancy
UPDATE common_drugs SET 
  default_dosage='1-0-1', 
  default_frequency='twice daily', 
  default_duration_days=7, 
  default_instructions='Take with food. Avoid in pregnancy.', 
  is_preferred=1, 
  pregnancy_safe='avoid'
WHERE name IN ('Vibramycin', 'Doxycycline', 'Tetracycline');

-- Co-trimoxazole
UPDATE common_drugs SET 
  default_dosage='1-0-1', 
  default_frequency='after meals', 
  default_duration_days=5, 
  default_instructions='Take with plenty of water.', 
  is_preferred=1, 
  pregnancy_safe='caution'
WHERE name IN ('Septran', 'Co-trimoxazole');

-- Warfarin - contraindicated
UPDATE common_drugs SET 
  default_dosage=' as directed ', 
  default_frequency='as directed', 
  default_duration_days=NULL, 
  default_instructions='Under specialist supervision only.', 
  is_preferred=0, 
  pregnancy_safe='avoid'
WHERE name IN ('Warfarin', 'Coumadin');

-- Isotretinoin - contraindicated
UPDATE common_drugs SET 
  default_dosage='as directed', 
  default_frequency='as directed', 
  default_duration_days=NULL, 
  default_instructions='Do not use in pregnancy. Requires pregnancy testing.', 
  is_preferred=0, 
  pregnancy_safe='avoid'
WHERE name IN ('Isotretinoin', 'Roaccutane', 'Accutane');

-- Misoprostol - contraindicated except obstetric
UPDATE common_drugs SET 
  default_dosage='as directed', 
  default_frequency='as directed', 
  default_duration_days=NULL, 
  default_instructions='Only under obstetric supervision.', 
  is_preferred=0, 
  pregnancy_safe='avoid'
WHERE name IN ('Misoprostol', 'Cytotec');

-- Statin - contraindicated
UPDATE common_drugs SET 
  default_dosage='as directed', 
  default_frequency='once daily', 
  default_duration_days=NULL, 
  default_instructions='Stop if pregnant or planning pregnancy.', 
  is_preferred=0, 
  pregnancy_safe='avoid'
WHERE name IN ('Atorva', 'Atorvastatin', 'Zocor', 'Simvastatin');

-- Captopril - ACE inhibitor
UPDATE common_drugs SET 
  default_dosage='as directed', 
  default_frequency='once daily', 
  default_duration_days=NULL, 
  default_instructions='Avoid in 2nd/3rd trimester. Fetal renal toxicity.', 
  is_preferred=0, 
  pregnancy_safe='caution'
WHERE name IN ('Capoten', 'Enalapril', 'Enalapril maleate');

-- Seeding complete. Each drug now has prefill data for medicine picker.