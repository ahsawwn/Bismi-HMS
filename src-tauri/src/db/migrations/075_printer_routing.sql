-- Settings → Printing rebuild: a named A4/desk printer (the 80mm thermal
-- printer already had `print.thermal_printer_name` since migration 013),
-- and a document-kind → printer routing table so every print action can be
-- resolved and checked before anything is sent to Windows.
-- Appended after 074_donor_screening.sql.

INSERT OR IGNORE INTO settings (key, value) VALUES
  ('print.desk_printer_name', ''),
  (
    'print.routing',
    '{"token_80mm":"thermal","iv_slip":"thermal","walkin_lab_receipt":"thermal","blood_issue_slip":"thermal","ot_booking_slip":"thermal","invoice":"thermal","prescription":"desk","lab_report":"desk","packet":"desk"}'
  );
