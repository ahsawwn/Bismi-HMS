-- Migration 058: drug catalogue details on prescription lines, and pick counts.
-- A line picked from common_drugs keeps the brand/generic/form/strength and the
-- catalogue's pregnancy_safe label it was prescribed with. Typed lines leave them NULL.

ALTER TABLE prescription_items ADD COLUMN drug_id INTEGER REFERENCES common_drugs(id);
ALTER TABLE prescription_items ADD COLUMN brand_name TEXT;
ALTER TABLE prescription_items ADD COLUMN generic_name TEXT;
ALTER TABLE prescription_items ADD COLUMN form TEXT;
ALTER TABLE prescription_items ADD COLUMN strength TEXT;
ALTER TABLE prescription_items ADD COLUMN pregnancy_safe TEXT
  CHECK (pregnancy_safe IN ('safe','caution','avoid','unknown') OR pregnancy_safe IS NULL);
ALTER TABLE prescription_items ADD COLUMN is_preferred INTEGER NOT NULL DEFAULT 0;

-- How often doctors picked each catalogue drug: orders the search results.
ALTER TABLE common_drugs ADD COLUMN form TEXT;
ALTER TABLE common_drugs ADD COLUMN strength TEXT;
ALTER TABLE common_drugs ADD COLUMN use_count INTEGER NOT NULL DEFAULT 0;

CREATE INDEX idx_common_drugs_use ON common_drugs(active, use_count DESC, name);
