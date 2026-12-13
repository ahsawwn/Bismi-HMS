-- Migration 049: Home visit support
-- Extends visits table with home visit tracking columns
-- Adds home_visit_address, home_visit_scheduled_at, home_visit_started_at, home_visit_ended_at
-- home_visit_nurse_id links to staff (nurse)
-- home_visit_duration_minutes tracks the visit duration
-- home_visit_charge_paise tracks the charge for the home visit

-- Add home visit columns to visits table (added after migration 048)
ALTER TABLE visits ADD COLUMN home_visit_address TEXT;
ALTER TABLE visits ADD COLUMN home_visit_scheduled_at TEXT;
ALTER TABLE visits ADD COLUMN home_visit_started_at TEXT;
ALTER TABLE visits ADD COLUMN home_visit_ended_at TEXT;
ALTER TABLE visits ADD COLUMN home_visit_nurse_id INTEGER REFERENCES staff(id);
ALTER TABLE visits ADD COLUMN home_visit_duration_minutes INTEGER;
ALTER TABLE visits ADD COLUMN home_visit_charge_paise INTEGER NOT NULL DEFAULT 0;

-- Create index for home visit queries by date
CREATE INDEX idx_visits_home ON visits(visit_type, home_visit_scheduled_at)
  WHERE visit_type = 'home_visit';

-- Add home visit event types to attendance_events if CHECK constraint exists
-- SQLite doesn't support ALTER CHECK, so we document the needed event types:
--   'home_visit_start', 'home_visit_end'
-- These are created via the attendance_service.rs create_home_visit attendance events

-- Default settings for home visit
INSERT INTO settings (key, value) VALUES
  ('home_visit.default_charge_paise', '200000'),
  ('home_visit.default_duration_minutes', '60')
ON CONFLICT(key) DO NOTHING;