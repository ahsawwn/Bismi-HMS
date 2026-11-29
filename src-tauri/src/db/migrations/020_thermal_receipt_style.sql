-- Configurable POS-80 receipt appearance. Appended after
-- 017_pdf_engine_per_kind.sql; runs as user_version 24. Defaults reproduce the
-- verified hybrid receipt: dithered icon, bold Font A hospital name, four-dot
-- line gap and the full 80mm (48-column) width.

INSERT OR IGNORE INTO settings (key, value) VALUES
  ('print.thermal_logo_enabled', 'true'),
  ('print.thermal_hospital_font', 'bold'),
  ('print.thermal_line_gap_dots', '4'),
  ('print.thermal_paper_width', '80mm');
