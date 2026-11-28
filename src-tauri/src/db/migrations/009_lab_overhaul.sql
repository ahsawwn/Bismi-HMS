-- Lab overhaul: test codes, formulas, result types, structured reference
-- ranges, profile codes + bundle price, and order-item provenance.
ALTER TABLE lab_tests ADD COLUMN code TEXT;
ALTER TABLE lab_tests ADD COLUMN formula TEXT;
ALTER TABLE lab_tests ADD COLUMN result_type TEXT NOT NULL DEFAULT 'numeric'
    CHECK (result_type IN ('numeric', 'text', 'positive_negative'));
ALTER TABLE lab_tests ADD COLUMN loinc_code TEXT;
CREATE UNIQUE INDEX idx_lab_tests_code ON lab_tests(code) WHERE code IS NOT NULL;

CREATE TABLE lab_reference_ranges (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    lab_test_id INTEGER NOT NULL REFERENCES lab_tests(id) ON DELETE CASCADE,
    gender TEXT CHECK (gender IS NULL OR gender IN ('male', 'female', 'other')),
    age_min_months INTEGER,
    age_max_months INTEGER,
    min_value REAL,
    max_value REAL,
    text_range TEXT,
    unit TEXT,
    notes TEXT,
    sort_order INTEGER NOT NULL DEFAULT 0
);
CREATE INDEX idx_lab_reference_ranges_test ON lab_reference_ranges(lab_test_id);

ALTER TABLE lab_profiles ADD COLUMN code TEXT;
ALTER TABLE lab_profiles ADD COLUMN price_paise INTEGER NOT NULL DEFAULT 0;
CREATE UNIQUE INDEX idx_lab_profiles_code ON lab_profiles(code) WHERE code IS NOT NULL;

ALTER TABLE lab_order_items ADD COLUMN ordered_via_profile_id INTEGER REFERENCES lab_profiles(id);
ALTER TABLE lab_order_items ADD COLUMN auto_computed INTEGER NOT NULL DEFAULT 0;
