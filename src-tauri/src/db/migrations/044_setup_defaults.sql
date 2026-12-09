-- One-click "Bismi Complex Hospital defaults" seed (seed_service).
-- users.must_change_password already exists (003/005/016), so this migration
-- only adds the seed marker. Existing users keep must_change_password = 0;
-- only accounts created by the seed get 1.
INSERT OR IGNORE INTO settings (key, value) VALUES
  ('setup.bismi_defaults_loaded', 'false');

-- Already seeded by 004 and 043; repeated so every install has them.
INSERT OR IGNORE INTO settings (key, value) VALUES
  ('branding.credit_username', 'ahsawwn'),
  ('branding.credit_website', 'ahsawwn.com'),
  ('branding.credit_enabled', 'true'),
  ('invoice.prefix', 'BCH');
