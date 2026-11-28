-- Direct printing and invoice paper formats.
-- Appended after 017_invoice_sequences.sql; runs as user_version 20.
-- Token slips should print at the desk by default; staff can still disable it.
-- The invoice format is a default only; the billing screen may override it.

UPDATE settings
   SET value = 'true'
 WHERE key = 'print.auto_token_slip'
   AND value = 'false';

INSERT OR IGNORE INTO settings (key, value) VALUES
  ('print.invoice_format', '80mm');
