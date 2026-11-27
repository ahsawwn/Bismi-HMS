-- One active stay per patient and one active stay per bed. Partial indexes let
-- history keep every past admission while the service maintains bed occupancy.
CREATE UNIQUE INDEX IF NOT EXISTS ux_admissions_active_patient
  ON admissions(patient_id) WHERE status = 'admitted';
CREATE UNIQUE INDEX IF NOT EXISTS ux_admissions_active_bed
  ON admissions(bed_id) WHERE status = 'admitted';

-- Ward names stay unique while the ward is in use; deactivated names may be
-- reused for a renamed unit.
CREATE UNIQUE INDEX IF NOT EXISTS ux_wards_active_name
  ON wards(name) WHERE active = 1;
