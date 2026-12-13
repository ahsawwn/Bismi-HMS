-- Migration 052: Add external_cost_paise to lab_tests
-- Adds external cost per test for IDC/dispatch tracking

ALTER TABLE lab_tests ADD COLUMN external_cost_paise INTEGER NOT NULL DEFAULT 0;

-- Seed default costs for known IDC tests
-- Realistic Pakistani external lab costs (what IDC charges the hospital):
-- Vit D: Rs 1,500 = 150,000 paise
-- Vit B12: Rs 1,200 = 120,000 paise
-- HbA1c: Rs 600 = 60,000 paise
-- TSH: Rs 500 = 50,000 paise
-- These are default costs; admins can edit in test editor

UPDATE lab_tests SET external_cost_paise = 150000 WHERE code = 'VITD';
UPDATE lab_tests SET external_cost_paise = 120000 WHERE code = 'VITB12';
UPDATE lab_tests SET external_cost_paise = 60000 WHERE code = 'HBA1C';
UPDATE lab_tests SET external_cost_paise = 50000 WHERE code = 'TSH';

-- Note: External cost is separate from patient charge.
-- Patient pays the visit charge; hospital pays the external lab cost as an expense.