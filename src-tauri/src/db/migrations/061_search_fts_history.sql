-- Migration 061: FTS5 prefix search for names + drugs, and a search-history
-- table so a user's own recent picks can be ranked first.
-- Generic-only catalogue rows (is_generic_entry = 1, migration 060) are kept
-- out of the drug index: they are not a prescribable brand, and gynec_repo's
-- advisory matcher already excludes them for the same reason.

CREATE VIRTUAL TABLE pakistani_names_fts USING fts5(
  name,
  content='pakistani_names',
  content_rowid='id',
  tokenize="unicode61 remove_diacritics 2"
);

INSERT INTO pakistani_names_fts(rowid, name)
  SELECT id, name FROM pakistani_names WHERE COALESCE(active, 1) = 1;

CREATE TRIGGER pakistani_names_ai AFTER INSERT ON pakistani_names
WHEN COALESCE(new.active, 1) = 1
BEGIN
  INSERT INTO pakistani_names_fts(rowid, name) VALUES (new.id, new.name);
END;

CREATE TRIGGER pakistani_names_ad AFTER DELETE ON pakistani_names BEGIN
  INSERT INTO pakistani_names_fts(pakistani_names_fts, rowid, name) VALUES ('delete', old.id, old.name);
END;

CREATE TRIGGER pakistani_names_au AFTER UPDATE ON pakistani_names BEGIN
  INSERT INTO pakistani_names_fts(pakistani_names_fts, rowid, name) VALUES ('delete', old.id, old.name);
  INSERT INTO pakistani_names_fts(rowid, name)
    SELECT new.id, new.name WHERE COALESCE(new.active, 1) = 1;
END;

CREATE VIRTUAL TABLE common_drugs_fts USING fts5(
  name,
  generic_name,
  content='common_drugs',
  content_rowid='id',
  tokenize="unicode61 remove_diacritics 2"
);

INSERT INTO common_drugs_fts(rowid, name, generic_name)
  SELECT id, name, COALESCE(generic_name, '') FROM common_drugs
  WHERE active = 1 AND COALESCE(is_generic_entry, 0) = 0;

CREATE TRIGGER common_drugs_ai AFTER INSERT ON common_drugs
WHEN new.active = 1 AND COALESCE(new.is_generic_entry, 0) = 0
BEGIN
  INSERT INTO common_drugs_fts(rowid, name, generic_name) VALUES (new.id, new.name, COALESCE(new.generic_name, ''));
END;

CREATE TRIGGER common_drugs_ad AFTER DELETE ON common_drugs BEGIN
  INSERT INTO common_drugs_fts(common_drugs_fts, rowid, name, generic_name)
    VALUES ('delete', old.id, old.name, COALESCE(old.generic_name, ''));
END;

CREATE TRIGGER common_drugs_au AFTER UPDATE ON common_drugs BEGIN
  INSERT INTO common_drugs_fts(common_drugs_fts, rowid, name, generic_name)
    VALUES ('delete', old.id, old.name, COALESCE(old.generic_name, ''));
  INSERT INTO common_drugs_fts(rowid, name, generic_name)
    SELECT new.id, new.name, COALESCE(new.generic_name, '')
    WHERE new.active = 1 AND COALESCE(new.is_generic_entry, 0) = 0;
END;

-- Per-user search/pick history, so a doctor's own recent names and drugs rise
-- to the top of their own suggestions (never shared across users).
CREATE TABLE search_history (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  user_id INTEGER NOT NULL REFERENCES users(id),
  entity_type TEXT NOT NULL CHECK (entity_type IN ('name', 'drug')),
  entity_id INTEGER NOT NULL,
  query_text TEXT NOT NULL,
  selected_at TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE INDEX idx_search_history_user ON search_history(user_id, entity_type, selected_at DESC);
