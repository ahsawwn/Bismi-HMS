-- Migration 067: gate printing the seeded drug purpose/instructions text
-- (066's indication / 056's default_instructions) behind a setting that
-- defaults OFF, pending medical-director review of that seeded content.
INSERT OR IGNORE INTO settings (key, value) VALUES
  ('prescription.show_drug_purpose', 'false');
