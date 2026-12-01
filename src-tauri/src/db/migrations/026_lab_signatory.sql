-- Report signatory, and the lab report goes live on its pdfme template. Every
-- other kind keeps its engine. Roll back in Settings → Templates.
INSERT INTO settings (key, value)
VALUES
  ('lab.pathologist_name', ''),
  ('lab.pathologist_pmdc', ''),
  ('pdf.engine.lab_report_a4', 'pdfme')
ON CONFLICT(key) DO UPDATE SET value = excluded.value
  WHERE key = 'pdf.engine.lab_report_a4';
