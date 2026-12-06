-- Blood bank: units received from external banks or private donors, cross-match
-- requests, cross-match records and transfusions. Bismi does not collect blood,
-- so there is no donor registry. Applied as user_version 39.
-- Compatibility is enforced in bloodbank_service (never only in the UI).

CREATE TABLE blood_units (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  bag_number TEXT NOT NULL UNIQUE,
  blood_group TEXT NOT NULL CHECK (blood_group IN ('A+','A-','B+','B-','AB+','AB-','O+','O-')),
  component TEXT NOT NULL CHECK (component IN ('whole','prbc','ffp','platelets','cryo')),
  collected_on TEXT NOT NULL,
  expiry_on TEXT NOT NULL CHECK (expiry_on >= collected_on),
  status TEXT NOT NULL DEFAULT 'available'
    CHECK (status IN ('available','reserved','crossmatched','issued','transfused','expired','discarded','returned')),
  source_blood_bank TEXT,
  source_ref TEXT,
  received_at TEXT NOT NULL DEFAULT (datetime('now')),
  received_by INTEGER REFERENCES users(id),
  cost_paise INTEGER NOT NULL DEFAULT 0 CHECK (cost_paise >= 0),
  notes TEXT,
  -- Last status change (issue, discard, return, expiry), UTC.
  status_changed_at TEXT,
  status_changed_by INTEGER REFERENCES users(id),
  status_reason TEXT,
  created_at TEXT NOT NULL DEFAULT (datetime('now'))
);
CREATE INDEX idx_blood_units_group_status ON blood_units(blood_group, status);
CREATE INDEX idx_blood_units_expiry ON blood_units(expiry_on);

CREATE TABLE blood_requests (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  visit_id INTEGER NOT NULL REFERENCES visits(id),
  requested_by INTEGER NOT NULL REFERENCES users(id),
  requested_at TEXT NOT NULL DEFAULT (datetime('now')),
  component TEXT NOT NULL CHECK (component IN ('whole','prbc','ffp','platelets','cryo')),
  units_requested INTEGER NOT NULL CHECK (units_requested > 0),
  urgency TEXT NOT NULL DEFAULT 'routine' CHECK (urgency IN ('routine','urgent','emergency')),
  indication TEXT,
  status TEXT NOT NULL DEFAULT 'pending'
    CHECK (status IN ('pending','matched','issued','partially_transfused','transfused','cancelled','rejected')),
  notes TEXT,
  closed_at TEXT,
  closed_by INTEGER REFERENCES users(id),
  close_reason TEXT,
  created_at TEXT NOT NULL DEFAULT (datetime('now'))
);
CREATE INDEX idx_blood_requests_visit ON blood_requests(visit_id);
CREATE INDEX idx_blood_requests_status ON blood_requests(status);

-- One row per unit tried for a request. Compatibility is never edited: a wrong
-- result is released and the unit is cross-matched again.
CREATE TABLE cross_matches (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  blood_request_id INTEGER NOT NULL REFERENCES blood_requests(id),
  blood_unit_id INTEGER NOT NULL REFERENCES blood_units(id),
  patient_blood_group TEXT NOT NULL,
  compatibility TEXT NOT NULL CHECK (compatibility IN ('compatible','incompatible','inconclusive')),
  method TEXT CHECK (method IS NULL OR method IN ('immediate_spin','gel_card','tube','iAT')),
  cross_matched_at TEXT NOT NULL DEFAULT (datetime('now')),
  cross_matched_by INTEGER NOT NULL REFERENCES users(id),
  verified_by INTEGER REFERENCES users(id),
  verified_at TEXT,
  notes TEXT,
  -- Set once when the request is cancelled and the unit goes back to stock.
  released_at TEXT,
  issued_at TEXT,
  issued_by INTEGER REFERENCES users(id),
  UNIQUE (blood_request_id, blood_unit_id),
  CHECK (verified_by IS NULL OR verified_by <> cross_matched_by)
);
CREATE INDEX idx_cross_matches_request ON cross_matches(blood_request_id);
CREATE INDEX idx_cross_matches_unit ON cross_matches(blood_unit_id);

CREATE TRIGGER cross_matches_result_locked BEFORE UPDATE ON cross_matches
WHEN NEW.blood_request_id IS NOT OLD.blood_request_id
  OR NEW.blood_unit_id IS NOT OLD.blood_unit_id
  OR NEW.patient_blood_group IS NOT OLD.patient_blood_group
  OR NEW.compatibility IS NOT OLD.compatibility
  OR NEW.method IS NOT OLD.method
  OR NEW.cross_matched_at IS NOT OLD.cross_matched_at
  OR NEW.cross_matched_by IS NOT OLD.cross_matched_by
  OR (OLD.verified_by IS NOT NULL AND NEW.verified_by IS NOT OLD.verified_by)
  OR (OLD.released_at IS NOT NULL AND NEW.released_at IS NOT OLD.released_at)
  OR (OLD.issued_at IS NOT NULL AND NEW.issued_at IS NOT OLD.issued_at)
BEGIN
  SELECT RAISE(ABORT, 'cross-match results cannot be edited; release and cross-match again');
END;
CREATE TRIGGER cross_matches_no_delete BEFORE DELETE ON cross_matches
BEGIN
  SELECT RAISE(ABORT, 'cross-match records cannot be deleted');
END;

CREATE TABLE transfusions (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  cross_match_id INTEGER NOT NULL UNIQUE REFERENCES cross_matches(id),
  visit_id INTEGER NOT NULL REFERENCES visits(id),
  started_at TEXT NOT NULL DEFAULT (datetime('now')),
  ended_at TEXT,
  started_by INTEGER NOT NULL REFERENCES users(id),
  ended_by INTEGER REFERENCES users(id),
  pre_vitals TEXT,
  post_vitals TEXT,
  reaction TEXT CHECK (reaction IS NULL OR reaction IN ('mild_febrile','allergic','hemolytic','trali','other')),
  reaction_details TEXT,
  units_given INTEGER NOT NULL DEFAULT 1 CHECK (units_given > 0),
  notes TEXT,
  reviewed_by INTEGER REFERENCES users(id),
  reviewed_at TEXT,
  review_notes TEXT
);
CREATE INDEX idx_transfusions_visit ON transfusions(visit_id);
CREATE INDEX idx_transfusions_started ON transfusions(started_at);

CREATE TRIGGER transfusions_no_delete BEFORE DELETE ON transfusions
BEGIN
  SELECT RAISE(ABORT, 'transfusion records cannot be deleted');
END;

INSERT OR IGNORE INTO settings (key, value) VALUES
  ('bloodbank.enabled', 'true'),
  ('bloodbank.expiry_warning_days', '7'),
  ('bloodbank.require_second_verification', 'true'),
  ('bloodbank.low_stock_threshold', '4'),
  ('bloodbank.require_reaction_review', 'true');
