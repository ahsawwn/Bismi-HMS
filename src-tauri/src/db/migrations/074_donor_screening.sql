-- Migration 074: donor screening (HBsAg/Anti-HCV/HIV/Typhidot/VDRL/MP) and
-- patient/donor haemoglobin for the Cross-Match Report. Additive only.
--
-- `donor_screenings` is one row per blood unit (not per cross-match): a unit
-- is screened once at the bench, independently of which patient it is later
-- cross-matched against. `hb_method` is free text (e.g. "Sahli", "HemoCue",
-- "auto-analyzer") -- no fixed enum, this varies by what the bench has.
--
-- `cross_matches.patient_hb`/`patient_hb_source`/`patient_hb_source_ref` are
-- a snapshot taken when the cross-match is created (patient_service's latest
-- HGB result within 7 days, else source='missing' until a manual entry is
-- recorded); `donor_hb` is snapshotted the first time the Cross-Match Report
-- is generated for that row, from whatever `donor_screenings.hb` holds then
-- -- screening commonly happens after the cross-match, at or before issue.
CREATE TABLE donor_screenings (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    blood_unit_id INTEGER NOT NULL UNIQUE REFERENCES blood_units(id),
    hb REAL,
    hb_method TEXT,
    hbsag TEXT CHECK (hbsag IN ('reactive', 'non_reactive', 'pending') OR hbsag IS NULL),
    anti_hcv TEXT CHECK (anti_hcv IN ('reactive', 'non_reactive', 'pending') OR anti_hcv IS NULL),
    hiv TEXT CHECK (hiv IN ('reactive', 'non_reactive', 'pending') OR hiv IS NULL),
    typhidot TEXT CHECK (typhidot IN ('reactive', 'non_reactive', 'pending') OR typhidot IS NULL),
    vdrl TEXT CHECK (vdrl IN ('reactive', 'non_reactive', 'pending') OR vdrl IS NULL),
    mp TEXT CHECK (mp IN ('positive', 'negative', 'pending') OR mp IS NULL),
    screened_at TEXT,
    screened_by INTEGER REFERENCES users(id),
    notes TEXT,
    created_at TEXT NOT NULL DEFAULT (datetime('now'))
);

ALTER TABLE cross_matches ADD COLUMN patient_hb REAL;
ALTER TABLE cross_matches ADD COLUMN donor_hb REAL;
ALTER TABLE cross_matches ADD COLUMN patient_hb_source TEXT;
ALTER TABLE cross_matches ADD COLUMN patient_hb_source_ref TEXT;
