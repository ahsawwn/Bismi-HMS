-- Template Studio: several templates per kind, one active per kind.
-- Rebuilds pdf_templates to drop the column-level UNIQUE on kind (SQLite cannot
-- drop it in place). Existing rows become active; the partial unique index keeps
-- exactly one active template per kind. Built-in rows are seeded at read time by
-- pdf_template_service (the builtin JSON lives in Rust, not in this file).
CREATE TABLE pdf_templates_new (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  kind TEXT NOT NULL,
  name TEXT NOT NULL,
  paper_width_mm REAL NOT NULL,
  paper_height_mm REAL NOT NULL,
  template_json TEXT NOT NULL,
  is_builtin INTEGER NOT NULL DEFAULT 0,
  is_active INTEGER NOT NULL DEFAULT 1,
  version INTEGER NOT NULL DEFAULT 1,
  updated_at TEXT NOT NULL DEFAULT (datetime('now')),
  updated_by INTEGER REFERENCES users(id)
);
INSERT INTO pdf_templates_new
  (id, kind, name, paper_width_mm, paper_height_mm, template_json,
   is_builtin, is_active, version, updated_at, updated_by)
  SELECT id, kind, name, paper_width_mm, paper_height_mm, template_json,
         is_builtin, 1, version, updated_at, updated_by
  FROM pdf_templates;
DROP TABLE pdf_templates;
ALTER TABLE pdf_templates_new RENAME TO pdf_templates;
CREATE UNIQUE INDEX idx_pdf_templates_active_kind
  ON pdf_templates(kind) WHERE is_active = 1;
