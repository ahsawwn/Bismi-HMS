-- Append-only payments ledger. One charge can have many payments; a charge's
-- state (unpaid/partial/paid/voided) is computed from these rows, never stored.
-- A correction is a second row with the negative amount that points at the
-- original (`reversal_of_payment_id`), so every total is a plain SUM over all
-- rows. `reversed_at`/`reversed_reason` only mark the original as corrected:
-- filtering on them would subtract a reversed payment twice.
--
-- DEPRECATED: visit_charges.paid_method. It is kept, unchanged, for one release
-- so the previous build can still read old charges. New charges leave it NULL
-- and nothing reads it any more.
CREATE TABLE payments (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  charge_id INTEGER NOT NULL REFERENCES visit_charges(id) ON DELETE RESTRICT,
  -- The shift that took the money. Its business date is the day-book date, so
  -- a night shift past midnight, or a balance paid days after the visit, lands
  -- on the day the cashier actually received it.
  shift_id INTEGER NOT NULL REFERENCES shifts(id) ON DELETE RESTRICT,
  amount_paise INTEGER NOT NULL CHECK (amount_paise != 0),
  method TEXT NOT NULL CHECK (method IN ('cash','card','jazzcash','easypaisa','raast','bank_transfer','cheque','other')),
  reference TEXT,       -- Raast TX id / JazzCash txn id / cheque number / card approval code
  received_at TEXT NOT NULL DEFAULT (datetime('now')),
  received_by INTEGER REFERENCES users(id),
  notes TEXT,
  reversal_of_payment_id INTEGER REFERENCES payments(id),
  reversed_at TEXT,
  reversed_reason TEXT,
  created_at TEXT NOT NULL DEFAULT (datetime('now'))
);
CREATE INDEX idx_payments_charge ON payments(charge_id);
CREATE INDEX idx_payments_shift ON payments(shift_id);
CREATE INDEX idx_payments_received_at ON payments(received_at);
CREATE INDEX idx_payments_method ON payments(method);
-- A payment can be reversed once.
CREATE UNIQUE INDEX idx_payments_reversal ON payments(reversal_of_payment_id)
  WHERE reversal_of_payment_id IS NOT NULL;

-- Backfill: every paid legacy charge gets one payment in its visit's shift.
-- Free (Rs 0) charges were marked paid too; there is no money to record.
-- Legacy totals left out voided charges and cancelled visits, so those get a
-- payment plus its reversal in the same shift: history kept, totals unchanged.
INSERT INTO payments (charge_id, shift_id, amount_paise, method, received_at, notes,
                      reversed_at, reversed_reason)
SELECT c.id, v.shift_id, c.amount_paise,
  CASE c.paid_method WHEN 'online' THEN 'bank_transfer' ELSE c.paid_method END,
  c.created_at,
  'Migrated from legacy paid_method',
  CASE WHEN c.voided_at IS NOT NULL OR v.status = 'cancelled' THEN datetime('now') END,
  CASE WHEN c.voided_at IS NOT NULL THEN 'Migrated: the charge was already voided'
       WHEN v.status = 'cancelled' THEN 'Migrated: the visit was already cancelled' END
FROM visit_charges c
JOIN visits v ON v.id = c.visit_id
WHERE c.paid_method IN ('cash', 'card', 'online') AND c.amount_paise > 0
ORDER BY c.id;

INSERT INTO payments (charge_id, shift_id, amount_paise, method, received_at, notes,
                      reversal_of_payment_id)
SELECT charge_id, shift_id, -amount_paise, method, received_at, reversed_reason, id
FROM payments WHERE reversed_at IS NOT NULL;

-- Enforced in the database too: rows never disappear and never change, except
-- for being marked reversed once.
CREATE TRIGGER payments_no_delete BEFORE DELETE ON payments
BEGIN
  SELECT RAISE(ABORT, 'payments are append-only');
END;
CREATE TRIGGER payments_no_edit
BEFORE UPDATE OF id, charge_id, shift_id, amount_paise, method, reference, received_at,
  received_by, notes, reversal_of_payment_id, created_at ON payments
BEGIN
  SELECT RAISE(ABORT, 'payments are append-only');
END;
CREATE TRIGGER payments_reversed_once
BEFORE UPDATE OF reversed_at, reversed_reason ON payments
WHEN OLD.reversed_at IS NOT NULL
BEGIN
  SELECT RAISE(ABORT, 'payment is already reversed');
END;

INSERT OR IGNORE INTO settings (key, value) VALUES
  ('raast.enabled', 'false'),
  ('raast.merchant_id', ''),        -- IBAN or Raast ID from the bank
  ('raast.merchant_name', ''),      -- up to 25 characters
  ('raast.merchant_city', ''),      -- up to 15 characters
  ('raast.mcc', '8062'),            -- merchant category code for hospitals
  ('payment.jazzcash_enabled', 'false'),
  ('payment.jazzcash_number', ''),
  ('payment.easypaisa_enabled', 'false'),
  ('payment.easypaisa_number', ''),
  ('payments.require_reference_for_non_cash', 'true');
