-- Every generated PDF is kept on disk under documents/patients/{patient_id}/
-- and registered here. Only the relative path is stored, never the bytes.
-- A regeneration of the same kind + ref on the same day overwrites the file
-- and updates its row (unique file_path).
CREATE TABLE saved_documents (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  patient_id INTEGER NOT NULL REFERENCES patients(id),
  visit_id INTEGER REFERENCES visits(id),
  kind TEXT NOT NULL,
  ref_table TEXT,
  ref_id INTEGER,
  file_path TEXT NOT NULL,
  size_bytes INTEGER NOT NULL,
  created_at TEXT NOT NULL DEFAULT (datetime('now')),
  created_by INTEGER REFERENCES users(id)
);
CREATE INDEX idx_saved_docs_patient ON saved_documents(patient_id, created_at DESC);
CREATE INDEX idx_saved_docs_visit ON saved_documents(visit_id);
CREATE UNIQUE INDEX idx_saved_docs_path ON saved_documents(file_path);
