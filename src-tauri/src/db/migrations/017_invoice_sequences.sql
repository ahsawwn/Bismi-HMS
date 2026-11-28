-- Invoice numbers must never be reused, even if an invoiced visit is later
-- removed by a raw database operation. The counter is durable per business
-- date, unlike COUNT(*) over surviving visits.

CREATE TABLE IF NOT EXISTS invoice_sequences (
  business_date TEXT PRIMARY KEY,
  last_seq INTEGER NOT NULL CHECK (last_seq >= 0)
);

-- Backfill from existing invoice numbers. The suffix is always four digits
-- under the documented {prefix}-{YYYYMMDD}-{seq:04} format.
INSERT INTO invoice_sequences (business_date, last_seq)
SELECT s.business_date, MAX(CAST(substr(v.invoice_number, -4) AS INTEGER))
FROM visits v
JOIN shifts s ON s.id = v.shift_id
WHERE v.invoice_number IS NOT NULL
GROUP BY s.business_date
ON CONFLICT (business_date) DO UPDATE SET
  last_seq = MAX(invoice_sequences.last_seq, excluded.last_seq);
