-- IV pharmacy slip: a random code printed on the slip and shown on the visit,
-- so the pharmacy can tell a real slip from a hand-made one. Issued once, the
-- first time a slip is printed, and never changed.
ALTER TABLE visits ADD COLUMN slip_code TEXT;
CREATE UNIQUE INDEX IF NOT EXISTS idx_visits_slip_code ON visits(slip_code)
  WHERE slip_code IS NOT NULL;

-- New PDF kinds start on the Rust builder like every other kind.
INSERT INTO settings (key, value)
VALUES ('pdf.engine.iv_order_80mm', 'printpdf')
ON CONFLICT(key) DO NOTHING;

-- Printed under the doctor's signature on the A4 prescription.
ALTER TABLE doctors ADD COLUMN pmdc_number TEXT;
