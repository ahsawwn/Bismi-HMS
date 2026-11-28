-- Custom pdfme templates per PDF kind. Built-ins are embedded in Rust and are
-- returned by the service when a row has not been saved yet.
CREATE TABLE pdf_templates (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  kind TEXT NOT NULL UNIQUE,
  name TEXT NOT NULL,
  paper_width_mm REAL NOT NULL,
  paper_height_mm REAL NOT NULL,
  template_json TEXT NOT NULL,
  is_builtin INTEGER NOT NULL DEFAULT 0,
  version INTEGER NOT NULL DEFAULT 1,
  updated_at TEXT NOT NULL DEFAULT (datetime('now')),
  updated_by INTEGER REFERENCES users(id)
);

INSERT INTO settings (key, value)
VALUES ('pdf.engine', 'pdfme')
ON CONFLICT(key) DO NOTHING;
