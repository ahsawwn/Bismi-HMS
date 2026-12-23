-- opd_required starts false; admin toggles true after nurses are trained on OPD vitals tab
INSERT OR IGNORE INTO settings (key, value) VALUES ('vitals.opd_required', 'false');
INSERT OR IGNORE INTO settings (key, value) VALUES ('vitals.waiver_roles', '["admin"]');
