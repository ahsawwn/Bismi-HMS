-- Developer credit printed small and gray at the foot of generated PDFs.
-- Applied at render time (branding_service), never stored in templates.
INSERT OR IGNORE INTO settings (key, value) VALUES
  ('branding.credit_enabled', 'true'),
  ('branding.credit_username', 'ahsawwn'),
  ('branding.credit_website', 'ahsawwn.com'),
  ('branding.credit_format', '{username} · {website}');
