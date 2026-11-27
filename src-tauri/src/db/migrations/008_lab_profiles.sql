-- Lab test profiles (panels): named groups of tests ordered together.
CREATE TABLE lab_profiles (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  name TEXT NOT NULL,
  description TEXT,
  category TEXT,
  sample_type TEXT,
  active INTEGER NOT NULL DEFAULT 1,
  created_at TEXT NOT NULL DEFAULT (datetime('now'))
);
CREATE UNIQUE INDEX idx_lab_profiles_name ON lab_profiles(name COLLATE NOCASE);

CREATE TABLE lab_profile_items (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  profile_id INTEGER NOT NULL REFERENCES lab_profiles(id) ON DELETE CASCADE,
  lab_test_id INTEGER NOT NULL REFERENCES lab_tests(id),
  UNIQUE(profile_id, lab_test_id)
);
CREATE INDEX idx_lab_profile_items_profile ON lab_profile_items(profile_id);

-- A profile is expanded into individual tests when ordered, so existing
-- orders and results need no new columns.
