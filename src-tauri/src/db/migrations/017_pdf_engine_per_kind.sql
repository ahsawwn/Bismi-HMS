-- Each PDF kind keeps the printpdf builder as its engine until its pdfme
-- template has been compared side by side and the kind is explicitly flipped.
INSERT INTO settings (key, value)
VALUES
  ('pdf.engine.token_80mm', 'printpdf'),
  ('pdf.engine.invoice_80mm', 'printpdf'),
  ('pdf.engine.invoice_a4', 'printpdf'),
  ('pdf.engine.invoice_a4_half', 'printpdf'),
  ('pdf.engine.prescription_a4', 'printpdf'),
  ('pdf.engine.lab_report_a4', 'printpdf'),
  ('pdf.engine.day_book_a4', 'printpdf'),
  ('pdf.engine.shift_closing_a4', 'printpdf'),
  ('pdf.engine.payroll_slip_a4', 'printpdf'),
  ('pdf.engine.payroll_summary_a4', 'printpdf'),
  ('pdf.engine.external_lab_a4', 'printpdf')
ON CONFLICT(key) DO NOTHING;
