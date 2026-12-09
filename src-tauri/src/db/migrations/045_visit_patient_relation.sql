-- Who a visit is for, relative to its patient record (a family member seen
-- under the same record). Nullable: desktop visits leave it out.
ALTER TABLE visits ADD COLUMN patient_relation TEXT
  CHECK (patient_relation IS NULL OR patient_relation IN ('self','spouse','child','parent','other'));
