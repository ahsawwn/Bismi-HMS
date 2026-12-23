-- Migration 070: in-house vs external(IDC) switch for lab_tests, independent of
-- `visibility` (which hides lab_only/referral tests entirely from doctor/reception
-- pickers -- a different, narrower concept). is_external is purely informational:
-- it drives a badge, a filter and bulk admin actions, never hides a test from
-- ordering. `source` records import provenance for idempotent re-imports.
ALTER TABLE lab_tests ADD COLUMN is_external INTEGER NOT NULL DEFAULT 0;
ALTER TABLE lab_tests ADD COLUMN source TEXT;

-- The 6 existing lab_only (referral) tests are already performed externally;
-- stamp them consistently even though their visibility/behaviour is unchanged.
UPDATE lab_tests SET is_external = 1 WHERE visibility = 'lab_only';
