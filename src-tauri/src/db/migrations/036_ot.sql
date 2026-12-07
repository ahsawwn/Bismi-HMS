-- Operation theatre: rooms, surgeries, the three-phase WHO surgical safety
-- checklist, consumables/implants and post-op rounds. Applied as user_version 40.
-- Rules (overlap, checklist gates, signature lock) live in ot_service.

-- visit_charges.category is a CHECK list, so the table is rebuilt to add the
-- surgery categories. Foreign keys are off while migrations run; every child
-- (payments, lab_order_items, trolley/night rows) keeps pointing at the name.
CREATE TABLE visit_charges_new (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  visit_id INTEGER NOT NULL REFERENCES visits(id) ON DELETE CASCADE,
  category TEXT NOT NULL CHECK (category IN
    ('doctor_fee','lab','pharmacy','other','surgery','ot_charges','anesthesia')),
  description TEXT NOT NULL,
  amount_paise INTEGER NOT NULL CHECK (amount_paise >= 0),
  paid_method TEXT CHECK (paid_method IN ('cash','card','online','unpaid') OR paid_method IS NULL),
  created_at TEXT NOT NULL DEFAULT (datetime('now')),
  voided_at TEXT,
  voided_reason TEXT
);
INSERT INTO visit_charges_new (id, visit_id, category, description, amount_paise, paid_method,
                               created_at, voided_at, voided_reason)
  SELECT id, visit_id, category, description, amount_paise, paid_method, created_at, voided_at,
         voided_reason
  FROM visit_charges;
DROP TABLE visit_charges;
ALTER TABLE visit_charges_new RENAME TO visit_charges;
CREATE INDEX idx_charges_visit ON visit_charges(visit_id);
CREATE INDEX idx_charges_category ON visit_charges(category);
CREATE INDEX idx_visit_charges_voided ON visit_charges(voided_at);

CREATE TABLE ot_rooms (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  name TEXT NOT NULL UNIQUE,
  room_type TEXT NOT NULL DEFAULT 'major' CHECK (room_type IN ('major','minor','procedure')),
  active INTEGER NOT NULL DEFAULT 1,
  notes TEXT
);

CREATE TABLE surgeries (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  visit_id INTEGER NOT NULL REFERENCES visits(id),
  admission_id INTEGER REFERENCES admissions(id),
  ot_room_id INTEGER NOT NULL REFERENCES ot_rooms(id),
  scheduled_date TEXT NOT NULL,
  scheduled_start TEXT,
  scheduled_duration_minutes INTEGER DEFAULT 60,
  primary_surgeon_id INTEGER NOT NULL REFERENCES doctors(id),
  assistant_surgeon_id INTEGER REFERENCES doctors(id),
  anesthetist_id INTEGER REFERENCES doctors(id),
  scrub_nurse_id INTEGER REFERENCES staff(id),
  circulating_nurse_id INTEGER REFERENCES staff(id),
  procedure_name TEXT NOT NULL,
  diagnosis TEXT,
  anesthesia_type TEXT CHECK (anesthesia_type IN ('general','spinal','epidural','local','sedation','regional','combined')),
  status TEXT NOT NULL DEFAULT 'scheduled'
    CHECK (status IN ('scheduled','pre_op','in_progress','completed','cancelled','postponed')),
  scheduled_by INTEGER REFERENCES users(id),
  scheduled_at TEXT NOT NULL DEFAULT (datetime('now')),
  started_at TEXT,
  ended_at TEXT,
  actual_duration_minutes INTEGER,
  pre_op_notes TEXT,
  intra_op_findings TEXT,
  procedure_performed TEXT,
  complications TEXT,
  post_op_plan TEXT,
  estimated_blood_loss_ml INTEGER,
  surgeon_signature_at TEXT,
  surgeon_signature_by INTEGER REFERENCES users(id),
  ot_charge_paise INTEGER DEFAULT 0,
  surgery_charge_paise INTEGER DEFAULT 0,
  anesthesia_charge_paise INTEGER DEFAULT 0,
  notes TEXT,
  created_at TEXT NOT NULL DEFAULT (datetime('now')),
  -- Pre-op
  fitness_status TEXT CHECK (fitness_status IS NULL OR fitness_status IN ('pending','fit','fit_with_risk','unfit')),
  consent_confirmed INTEGER NOT NULL DEFAULT 0,
  -- Post-op plan, itemised for the operative notes
  post_op_diet TEXT,
  post_op_mobility TEXT,
  post_op_drains TEXT,
  post_op_follow_up TEXT,
  -- Linked visit charges (NULL until billed)
  ot_charge_id INTEGER REFERENCES visit_charges(id),
  surgery_charge_id INTEGER REFERENCES visit_charges(id),
  anesthesia_charge_id INTEGER REFERENCES visit_charges(id),
  -- Cancel / postpone
  status_reason TEXT,
  status_changed_at TEXT,
  status_changed_by INTEGER REFERENCES users(id),
  postpone_count INTEGER NOT NULL DEFAULT 0,
  updated_at TEXT NOT NULL DEFAULT (datetime('now')),
  CHECK (scheduled_duration_minutes IS NULL OR scheduled_duration_minutes BETWEEN 5 AND 1440),
  CHECK (ot_charge_paise >= 0 AND surgery_charge_paise >= 0 AND anesthesia_charge_paise >= 0)
);
CREATE INDEX idx_surgeries_date ON surgeries(scheduled_date);
CREATE INDEX idx_surgeries_visit ON surgeries(visit_id);
CREATE INDEX idx_surgeries_status ON surgeries(status);
CREATE INDEX idx_surgeries_ot ON surgeries(ot_room_id, scheduled_date);
CREATE INDEX idx_surgeries_admission ON surgeries(admission_id);

-- Surgeries are cancelled, never deleted.
CREATE TRIGGER surgeries_no_delete BEFORE DELETE ON surgeries
BEGIN
  SELECT RAISE(ABORT, 'surgeries cannot be deleted; cancel instead');
END;

CREATE TABLE surgical_checklists (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  surgery_id INTEGER NOT NULL UNIQUE REFERENCES surgeries(id) ON DELETE CASCADE,
  signin_patient_identity_confirmed INTEGER DEFAULT 0,
  signin_site_confirmed INTEGER DEFAULT 0,
  signin_consent_signed INTEGER DEFAULT 0,
  signin_allergies_checked INTEGER DEFAULT 0,
  signin_difficult_airway_risk INTEGER DEFAULT 0,
  signin_blood_loss_risk INTEGER DEFAULT 0,
  signin_completed_at TEXT,
  signin_completed_by INTEGER REFERENCES users(id),
  timeout_team_introductions INTEGER DEFAULT 0,
  timeout_patient_name_confirmed INTEGER DEFAULT 0,
  timeout_procedure_confirmed INTEGER DEFAULT 0,
  timeout_critical_events_reviewed INTEGER DEFAULT 0,
  timeout_imaging_displayed INTEGER DEFAULT 0,
  timeout_antibiotic_given INTEGER DEFAULT 0,
  timeout_completed_at TEXT,
  timeout_completed_by INTEGER REFERENCES users(id),
  signout_procedure_named INTEGER DEFAULT 0,
  signout_instrument_count_correct INTEGER DEFAULT 0,
  signout_specimen_labeled INTEGER DEFAULT 0,
  signout_equipment_issues INTEGER DEFAULT 0,
  signout_recovery_plan_reviewed INTEGER DEFAULT 0,
  signout_completed_at TEXT,
  signout_completed_by INTEGER REFERENCES users(id),
  notes TEXT,
  -- Emergency override: the phase was completed without every tick (audited).
  signin_override_reason TEXT,
  timeout_override_reason TEXT,
  signout_override_reason TEXT
);

-- A completed phase is a signed record.
CREATE TRIGGER surgical_checklists_phase_locked BEFORE UPDATE ON surgical_checklists
WHEN (OLD.signin_completed_at IS NOT NULL AND (
        NEW.signin_completed_at IS NOT OLD.signin_completed_at
     OR NEW.signin_patient_identity_confirmed IS NOT OLD.signin_patient_identity_confirmed
     OR NEW.signin_site_confirmed IS NOT OLD.signin_site_confirmed
     OR NEW.signin_consent_signed IS NOT OLD.signin_consent_signed
     OR NEW.signin_allergies_checked IS NOT OLD.signin_allergies_checked
     OR NEW.signin_difficult_airway_risk IS NOT OLD.signin_difficult_airway_risk
     OR NEW.signin_blood_loss_risk IS NOT OLD.signin_blood_loss_risk))
  OR (OLD.timeout_completed_at IS NOT NULL AND (
        NEW.timeout_completed_at IS NOT OLD.timeout_completed_at
     OR NEW.timeout_team_introductions IS NOT OLD.timeout_team_introductions
     OR NEW.timeout_patient_name_confirmed IS NOT OLD.timeout_patient_name_confirmed
     OR NEW.timeout_procedure_confirmed IS NOT OLD.timeout_procedure_confirmed
     OR NEW.timeout_critical_events_reviewed IS NOT OLD.timeout_critical_events_reviewed
     OR NEW.timeout_imaging_displayed IS NOT OLD.timeout_imaging_displayed
     OR NEW.timeout_antibiotic_given IS NOT OLD.timeout_antibiotic_given))
  OR (OLD.signout_completed_at IS NOT NULL AND (
        NEW.signout_completed_at IS NOT OLD.signout_completed_at
     OR NEW.signout_procedure_named IS NOT OLD.signout_procedure_named
     OR NEW.signout_instrument_count_correct IS NOT OLD.signout_instrument_count_correct
     OR NEW.signout_specimen_labeled IS NOT OLD.signout_specimen_labeled
     OR NEW.signout_equipment_issues IS NOT OLD.signout_equipment_issues
     OR NEW.signout_recovery_plan_reviewed IS NOT OLD.signout_recovery_plan_reviewed))
BEGIN
  SELECT RAISE(ABORT, 'a completed checklist phase cannot be changed');
END;

CREATE TABLE surgery_consumables (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  surgery_id INTEGER NOT NULL REFERENCES surgeries(id) ON DELETE CASCADE,
  name TEXT NOT NULL,
  quantity INTEGER NOT NULL DEFAULT 1 CHECK (quantity > 0),
  unit_price_paise INTEGER NOT NULL DEFAULT 0 CHECK (unit_price_paise >= 0),
  total_paise INTEGER NOT NULL DEFAULT 0 CHECK (total_paise >= 0),
  is_implant INTEGER DEFAULT 0,
  lot_number TEXT,
  notes TEXT,
  charge_id INTEGER REFERENCES visit_charges(id),
  added_by INTEGER REFERENCES users(id),
  added_at TEXT NOT NULL DEFAULT (datetime('now')),
  CHECK (is_implant = 0 OR (lot_number IS NOT NULL AND trim(lot_number) <> ''))
);
CREATE INDEX idx_surgery_consumables_surgery ON surgery_consumables(surgery_id);

-- Post-op rounds are the follow-up record: append-only.
CREATE TABLE post_op_rounds (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  surgery_id INTEGER NOT NULL REFERENCES surgeries(id),
  recorded_at TEXT NOT NULL DEFAULT (datetime('now')),
  recorded_by INTEGER NOT NULL REFERENCES users(id),
  vitals TEXT,
  wound_status TEXT CHECK (wound_status IS NULL OR wound_status IN ('clean','oozing','infected','dehisced')),
  drain_output_ml INTEGER CHECK (drain_output_ml IS NULL OR drain_output_ml >= 0),
  urine_output_ml INTEGER CHECK (urine_output_ml IS NULL OR urine_output_ml >= 0),
  pain_management TEXT,
  notes TEXT
);
CREATE INDEX idx_post_op_rounds_surgery ON post_op_rounds(surgery_id, recorded_at);
CREATE TRIGGER post_op_rounds_no_update BEFORE UPDATE ON post_op_rounds
BEGIN
  SELECT RAISE(ABORT, 'post-op rounds are append-only');
END;
CREATE TRIGGER post_op_rounds_no_delete BEFORE DELETE ON post_op_rounds
BEGIN
  SELECT RAISE(ABORT, 'post-op rounds are append-only');
END;

-- Blood requests raised for a surgery (the request itself lives in the blood bank).
CREATE TABLE surgery_blood_requests (
  surgery_id INTEGER NOT NULL REFERENCES surgeries(id),
  blood_request_id INTEGER NOT NULL UNIQUE REFERENCES blood_requests(id),
  PRIMARY KEY (surgery_id, blood_request_id)
);

-- Signed consent scan (image), one current per surgery.
CREATE TABLE surgery_consent_scans (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  surgery_id INTEGER NOT NULL REFERENCES surgeries(id),
  mime TEXT NOT NULL CHECK (mime IN ('image/jpeg','image/png','image/webp')),
  data BLOB NOT NULL,
  uploaded_by INTEGER NOT NULL REFERENCES users(id),
  uploaded_at TEXT NOT NULL DEFAULT (datetime('now'))
);
CREATE INDEX idx_surgery_consent_scans_surgery ON surgery_consent_scans(surgery_id, id);

INSERT OR IGNORE INTO settings (key, value) VALUES
  ('ot.procedure_list', '["Appendectomy","Cholecystectomy","Hernia repair - inguinal","Hernia repair - umbilical","Hemorrhoidectomy","C-Section","Hysterectomy - abdominal","Hysterectomy - vaginal","Ovarian cystectomy","Circumcision","Hydrocele repair","Fracture fixation","Wound debridement","Abscess drainage"]'),
  ('ot.enabled', 'true'),
  ('ot.safety_checklist_required', 'true'),
  ('ot.default_anesthesia', '{}'),
  ('ot.report_hours_before', '2'),
  ('ot.npo_hours', '8'),
  ('bloodbank.crossmatch_for_surgery', 'true');
