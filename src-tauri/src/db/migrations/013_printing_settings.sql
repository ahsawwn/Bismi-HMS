-- Printing preferences (80mm thermal + A4 clinical documents).
-- Appended after 012_doctor_duty_notifications.sql; runs as user_version 15.
-- Values are strings because settings is a key/value table; booleans are
-- stored as the lowercase literals 'true' / 'false'.

INSERT OR IGNORE INTO settings (key, value) VALUES
  ('print.auto_token_slip', 'false'),
  ('print.auto_invoice_receipt', 'false'),
  ('print.thermal_printer_name', ''),
  ('print.thermal_footer_message', 'Thank you for visiting!'),
  ('queue.display_show_full_name', 'false');
