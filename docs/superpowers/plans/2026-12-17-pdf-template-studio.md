# PDF Template Studio Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Replace the single-template-per-kind PDF editor with a Template
Studio: a list of templates per kind (built-in + any number of custom),
a full-screen editor with every pdfme schema plugin wired in, sample
preview, duplicate/import/export, and an explicit Set Active step.

**Architecture:** `pdf_templates` grows an `is_active` column with a
partial unique index (one active row per `kind`); the service gains
by-id CRUD + activate/reset/reload on top of today's kind-keyed
get/save/reset. Tauri commands and the Axum dispatcher stay thin
wrappers over the same service, as everywhere else in this codebase.
The frontend gets a two-route Studio (`/settings/templates` list,
`/settings/templates/:id` editor) replacing today's Settings tab, and
`shared/lib/pdf.ts`'s plugin map grows from 5 to the full pdfme set
(including `barcodes.qrcode`), which is the actual fix for "can't add a
table/QR field."

**Tech Stack:** Rust (rusqlite, Axum, Tauri commands), React + TanStack
Query, `@pdfme/ui` / `@pdfme/schemas` / `@pdfme/generator` 6.2.8, Zod,
React Router v6.

**Spec:** `docs/superpowers/specs/2026-12-17-pdf-template-studio-design.md`

## Global Constraints

- `@pdfme/schemas` 6.2.8 has no top-level `qrcode` export — QR and ten
  barcode symbologies live under `barcodes.*` (`barcodes.qrcode`,
  `barcodes.ean13`, …); each must be registered under its own schema
  `type` key in the plugin map.
- Every new mutating command maps to the existing `"manage_settings"`
  permission in `auth::permissions::permission_for`, on top of the
  existing `ADMIN_ONLY` role capability check (additive — never replace
  the role check).
- Editing a built-in row (`is_builtin = 1`) keeps it `is_builtin = 1` and
  bumps `version`; it never forks to a custom row. Only
  `create_template`/`duplicate_template`/`import_template_json` ever
  write `is_builtin = 0`.
- Built-in rows can never be deleted (`TEMPLATE_IS_BUILTIN`); this also
  guarantees every kind always has ≥1 template, so there is no separate
  "last template of kind" refusal to implement.
- `reload_builtin_templates()` must never touch an `is_builtin = 0` row.
- No change to `pdf_template_service::engine_for`/`set_engine`/
  `list_engines` (the pdfme-vs-printpdf per-kind switch) — untouched.
- 80mm paper-width enforcement is frontend-only (a warning on change),
  per the design; the service only rejects non-finite/≤0 sizes.
- Next migration file is `068_pdf_template_studio.sql`, applied as
  schema version 72 (current `MIGRATIONS` array has 71 entries).

## Review Focus

- Deleting the active (or only non-deletable, i.e. built-in) template of
  a kind must be refused with a clear code, not leave the kind with zero
  active rows. → Task 3.
- Importing malformed JSON (unparsable, or missing `basePdf`/`schemas`)
  must be rejected with a validation message, never panic or insert a
  broken row. → Task 3.
- Two concurrent `set_active_template` calls on templates of the same
  kind must not both succeed as active; the partial unique index must
  turn the loser into a clean, mapped error, not a raw SQLite message.
  → Task 3.
- A saved template whose `schemas` contain a type with no registered
  plugin (e.g. an older export, or a future pdfme type) must still
  generate a PDF, silently dropping only that field — both for
  `renderPdf`/`renderAndSavePdf` and for the Studio's sample preview.
  → Task 5.
- `reload_builtin_templates()` must leave every `is_builtin = 0` row's
  `template_json`/`version` untouched, proven by a test that edits a
  built-in, creates a custom duplicate, reloads, and asserts the custom
  row is byte-identical while the built-in reverted. → Task 3.

---

## Task 1: Migration 068 — schema change

**Files:**
- Create: `src-tauri/src/db/migrations/068_pdf_template_studio.sql`
- Modify: `src-tauri/src/db/migrations.rs` (add `include_str!` entry,
  bump `MIGRATIONS: [&str; 71]` to `72`, extend the version comment)
- Test: `src-tauri/src/db/migrations.rs` (existing migration-smoke test
  module, if one runs every migration against a fresh DB — extend it to
  assert the new column/index exist)

**Interfaces:**
- Produces: `pdf_templates.is_active INTEGER NOT NULL DEFAULT 1` and
  `idx_pdf_templates_active_kind` (unique, `WHERE is_active = 1`), with
  the column-level `UNIQUE` on `kind` gone. Every later task's repo/
  service code assumes this shape.

- [ ] **Step 1: Write the migration SQL**

Rebuild the table (SQLite can't drop a column-level `UNIQUE` in place),
following the `034_nursing.sql`/`036_ot.sql` rebuild pattern — new table,
copy rows, drop old, rename, recreate any indexes:

```sql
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
```

Row seeding (one real row per `KINDS` entry, using Rust-embedded builtin
JSON) does **not** belong in this SQL file — the JSON text lives in
`include_str!` constants in `pdf_template_service.rs`, not in the
migration. Task 3 adds an idempotent `ensure_builtin_rows` step inside
the service (called from `list()`/`get_active_template()`/`get_template
()`) that inserts a missing kind's builtin row on first read. This still
satisfies the design's "every kind always has a real, distinct-id row"
requirement; it just lands at first read instead of at migration time.

- [ ] **Step 2: Wire it into `migrations.rs`**

Add `include_str!("migrations/068_pdf_template_studio.sql"),` as the new
last entry, change `[&str; 71]` to `[&str; 72]`, and append a clause to
the version comment: `068_pdf_template_studio.sql runs as version 72
(rebuilds pdf_templates: drops the column UNIQUE on kind, adds
is_active + a partial unique index).`

- [ ] **Step 3: Run the full migration suite**

Run: `cargo test --lib migrations`
Expected: PASS, including whatever existing test asserts
`CURRENT_VERSION` / applies every migration against a throwaway DB.

- [ ] **Step 4: Commit**

```bash
git add src-tauri/src/db/migrations/068_pdf_template_studio.sql src-tauri/src/db/migrations.rs
git commit -m "feat(pdf-templates): add is_active column and partial unique index"
```

---

## Task 2: Models + repository layer

**Files:**
- Modify: `src-tauri/src/models/pdf_template.rs`
- Modify: `src-tauri/src/db/repositories/pdf_template_repo.rs`

**Interfaces:**
- Consumes: the `pdf_templates` shape from Task 1.
- Produces (for Task 3): every repo function below, and
  `PdfTemplate.is_active: bool`.

- [ ] **Step 1: Extend `models/pdf_template.rs`**

Add `pub is_active: bool,` to `PdfTemplate` (after `is_builtin`).
Add new structs:

```rust
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreatePdfTemplate {
    pub kind: String,
    pub name: String,
    pub paper_width_mm: f64,
    pub paper_height_mm: f64,
    pub template_json: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DuplicatePdfTemplate {
    pub new_name: String,
}
```

`SavePdfTemplate` (existing) keeps its shape and becomes the input to
`update_template`.

- [ ] **Step 2: Rewrite `pdf_template_repo.rs`**

Replace `map_row`'s column list to include `is_active` and add these
functions (signatures the service in Task 3 calls):

```rust
pub fn find_by_id(connection: &Connection, id: i64) -> Result<Option<PdfTemplate>, AppError>
pub fn find_active(connection: &Connection, kind: &str) -> Result<Option<PdfTemplate>, AppError>
pub fn all(connection: &Connection) -> Result<Vec<PdfTemplate>, AppError> // ORDER BY kind, is_active DESC, name
pub fn any_for_kind(connection: &Connection, kind: &str) -> Result<bool, AppError>

#[allow(clippy::too_many_arguments)]
pub fn insert(
    connection: &Connection, kind: &str, name: &str,
    paper_width_mm: f64, paper_height_mm: f64, template_json: &str,
    is_builtin: bool, is_active: bool, version: i64, updated_by: Option<i64>,
) -> Result<i64, AppError> // returns last_insert_rowid()

#[allow(clippy::too_many_arguments)]
pub fn update_content(
    connection: &Connection, id: i64, name: &str,
    paper_width_mm: f64, paper_height_mm: f64, template_json: &str,
    version: i64, updated_by: Option<i64>,
) -> Result<(), AppError> // never touches is_builtin/is_active

pub fn set_active(connection: &Connection, id: i64, kind: &str) -> Result<(), AppError>
pub fn delete(connection: &Connection, id: i64) -> Result<(), AppError>
```

`set_active` runs two statements against the *same* `connection` (the
caller passes a `Transaction` deref'd to `&Connection`, same as every
other multi-statement write in this codebase): first
`UPDATE pdf_templates SET is_active = 0 WHERE kind = ?1`, then
`UPDATE pdf_templates SET is_active = 1 WHERE id = ?2`. Map the partial
unique index's `SQLITE_CONSTRAINT` (if it ever fires — it shouldn't,
given the two-step clear-then-set order, but map it defensively) to
`AppError::Domain { code: "TEMPLATE_ACTIVATION_CONFLICT", .. }` rather
than letting `rusqlite::Error` surface raw.

Remove the old `find(kind)`/`save(kind, …)` kind-keyed functions — Task
3 replaces every call site.

- [ ] **Step 3: Compile-check**

Run: `cargo check -p bismi-complex-hospital` (or the crate's actual
package name from `Cargo.toml`)
Expected: errors only in `pdf_template_service.rs` (not yet updated) —
confirms the repo file itself compiles standalone up to its callers.

- [ ] **Step 4: Commit**

```bash
git add src-tauri/src/models/pdf_template.rs src-tauri/src/db/repositories/pdf_template_repo.rs
git commit -m "feat(pdf-templates): by-id repository functions for multi-template support"
```

---

## Task 3: Service layer rewrite

**Files:**
- Modify: `src-tauri/src/services/pdf_template_service.rs`
- Modify: `src-tauri/src/services/pdf_template_service/pdf_template_tests.rs`

**Interfaces:**
- Consumes: Task 2's repo functions; `KINDS`/`builtin_json`/`metadata`
  (existing, unchanged).
- Produces (for Task 4): every function below with these exact
  signatures — Task 4's commands/dispatch call them verbatim.

```rust
pub fn list(db_path: &Path) -> Result<Vec<PdfTemplate>, AppError>
pub fn get_template(db_path: &Path, id: i64) -> Result<PdfTemplate, AppError>
pub fn get_active_template(db_path: &Path, kind: &str) -> Result<PdfTemplate, AppError>
pub fn create_template(db_path: &Path, input: CreatePdfTemplate, actor: &str) -> Result<PdfTemplate, AppError>
pub fn update_template(db_path: &Path, id: i64, input: SavePdfTemplate, actor: &str) -> Result<PdfTemplate, AppError>
pub fn duplicate_template(db_path: &Path, id: i64, input: DuplicatePdfTemplate, actor: &str) -> Result<PdfTemplate, AppError>
pub fn delete_template(db_path: &Path, id: i64, actor: &str) -> Result<(), AppError>
pub fn set_active_template(db_path: &Path, id: i64, actor: &str) -> Result<PdfTemplate, AppError>
pub fn reset_template_to_builtin(db_path: &Path, id: i64, actor: &str) -> Result<PdfTemplate, AppError>
pub fn import_template_json(db_path: &Path, kind: &str, name: &str, paper_width_mm: f64, paper_height_mm: f64, template_json: &str, actor: &str) -> Result<PdfTemplate, AppError>
pub fn export_template_json(db_path: &Path, id: i64) -> Result<String, AppError>
pub fn reload_builtin_templates(db_path: &Path, actor: &str) -> Result<usize, AppError> // count reset
```

- [ ] **Step 1: Write failing tests in `pdf_template_tests.rs`** (one
  `#[test]` fn per bullet; use the module's existing temp-DB helper)

```rust
#[test]
fn ensure_builtin_rows_seeds_every_kind_once() {
    // list() on a fresh DB returns len == KINDS.len(), all is_builtin=true, is_active=true;
    // calling list() again does not duplicate rows (same ids, same count).
}

#[test]
fn delete_refuses_a_builtin_template() {
    // delete_template(db, <a builtin id>, "admin") -> Err with code "TEMPLATE_IS_BUILTIN"
}

#[test]
fn delete_refuses_the_active_template_with_siblings() {
    // duplicate a builtin, set_active_template on the duplicate, then
    // delete_template(duplicate.id) -> Err "CANNOT_DELETE_ACTIVE";
    // after set_active_template(builtin.id), delete_template(duplicate.id) succeeds
}

#[test]
fn import_rejects_json_without_base_pdf_or_schemas() {
    // import_template_json(..., "{}", ...) -> Err(AppError::Validation(_))
    // import_template_json(..., "not json", ...) -> Err(AppError::Validation(_))
}

#[test]
fn set_active_template_is_exclusive_per_kind() {
    // duplicate a builtin -> set_active_template(duplicate.id) ->
    // get_active_template(kind).id == duplicate.id, and the builtin row's
    // is_active is now false (read it back via list())
}

#[test]
fn update_template_on_a_builtin_row_keeps_is_builtin_true() {
    // update_template(builtin.id, new SavePdfTemplate{...}) -> is_builtin still true, version bumped
}

#[test]
fn reload_builtin_templates_never_touches_custom_rows() {
    // update_template(builtin.id, edited_json) to change it from source;
    // duplicate_template(builtin.id, "My Copy") -> custom row;
    // reload_builtin_templates(db, "admin");
    // assert builtin row's template_json == original builtin_json(kind) again;
    // assert custom row's template_json is unchanged from what duplicate_template wrote
}

#[test]
fn reset_template_to_builtin_refuses_a_custom_row() {
    // reset_template_to_builtin(custom.id) -> Err, e.g. "TEMPLATE_NOT_BUILTIN"
}
```

- [ ] **Step 2: Run tests to verify they fail**

Run: `cargo test --lib pdf_template_tests -- --nocapture`
Expected: FAIL — functions referenced don't exist yet (compile error is
an acceptable "fails" for a not-yet-written API).

- [ ] **Step 3: Implement the service**

- `fn ensure_builtin_rows(connection: &Connection) -> Result<(), AppError>`
  (private): for each `(kind, name, w, h)` in `KINDS`, if
  `!pdf_template_repo::any_for_kind(connection, kind)?`, call
  `pdf_template_repo::insert(connection, kind, name, w, h,
  builtin_json(kind)?, true, true, 1, None)`. Call this at the top of
  `list`, `get_template`, `get_active_template` (each opens its own
  connection today, matching the existing per-call `db::open` pattern).
- `list`: `ensure_builtin_rows` then `pdf_template_repo::all`.
- `get_active_template(kind)`: `metadata(kind)?` (keeps the
  `NotFound` for an unknown kind), `ensure_builtin_rows`, then
  `pdf_template_repo::find_active(kind)?.ok_or_else(|| NotFound)`; fill
  `.credit` via `branding_service::credit_for_kind` exactly as today's
  `get` does.
- `get_template(id)`: `ensure_builtin_rows`, then
  `pdf_template_repo::find_by_id(id)?.ok_or_else(|| NotFound)`.
- `validate(input)` (extend the existing fn): also require
  `value.get("basePdf").is_some()` alongside the existing `schemas`
  check, erroring `AppError::Validation("template JSON must contain
  basePdf and schemas".into())`.
- `create_template`: `metadata(&input.kind)?`, `validate(&input as a
  SavePdfTemplate-shaped check)?` (reuse `validate` by constructing the
  shared check, or inline the same two assertions), insert with
  `is_builtin = false, is_active = false, version = 1`; audit
  `pdf_template.created`.
- `update_template(id, input)`: load current row (`get_template(id)`),
  `validate(&input)?`, `update_content(id, …, version = current.version
  + 1, …)` — **does not touch `is_builtin`/`is_active`**; audit
  `pdf_template.saved` (reuse existing audit action name).
- `duplicate_template(id, input)`: load source (`get_template(id)`),
  insert a new row with the source's `kind`/paper/`template_json`,
  `name = input.new_name.trim()`, `is_builtin = false, is_active =
  false, version = 1`; audit `pdf_template.duplicated`.
- `delete_template(id)`: load row; `is_builtin` ⇒
  `Err(Domain{code:"TEMPLATE_IS_BUILTIN", ..})`; `is_active` ⇒
  `Err(Domain{code:"CANNOT_DELETE_ACTIVE", ..})`; else
  `pdf_template_repo::delete(id)`; audit `pdf_template.deleted`.
- `set_active_template(id)`: load row (for its `kind` and to 404 early),
  `pdf_template_repo::set_active(id, &row.kind)`, audit
  `pdf_template.activated`; return `get_template(id)`.
- `reset_template_to_builtin(id)`: load row; `!is_builtin` ⇒
  `Err(Domain{code:"TEMPLATE_NOT_BUILTIN", ..})`; else
  `update_content(id, name_from_metadata, w, h, builtin_json(kind)?,
  version = current.version + 1, actor_id)`; audit
  `pdf_template.reset`.
- `import_template_json(kind, name, w, h, json, actor)`: same validation
  + insert path as `create_template`, wrapped so the frontend's "Import
  JSON" flow and "New Template" flow share one code path; audit
  `pdf_template.imported`.
- `export_template_json(id)`: `get_template(id)?.template_json`.
- `reload_builtin_templates(actor)`: one transaction; for every row
  where `is_builtin = 1` (fresh `ensure_builtin_rows` first so a kind
  added since last run is included), `update_content(id, name, w, h,
  builtin_json(kind)?, version + 1, actor_id)`; audit
  `pdf_template.builtins_reloaded` with the count; return the count.
- Map `rusqlite::Error` carrying `SQLITE_CONSTRAINT` from `set_active`
  through the repo function (Task 2) rather than here.
- Keep `engine_for`/`list_engines`/`set_engine`/`builtin_json`/
  `metadata`/`KINDS` exactly as they are today.
- **Compilation-order ruling (preflight):** `cargo test --lib` requires
  the *whole* crate to compile — unlike the frontend's per-file `tsc`
  errors, a dangling reference anywhere is a hard build failure. Task 4
  is the task that rewires `commands/pdf.rs` and `server/dispatch.rs` off
  the old kind-keyed names, but it runs after this task. So this task
  **keeps the three old kind-keyed functions as thin compatibility
  wrappers**, implemented in terms of the new by-id functions, so the
  crate still compiles (and `commands/pdf.rs`/`dispatch.rs`, untouched
  until Task 4, keep working unchanged):
  - `pub fn get(db_path: &Path, kind: &str) -> Result<PdfTemplate, AppError>`
    → delegates to `get_active_template(db_path, kind)`.
  - `pub fn save(db_path: &Path, kind: &str, input: SavePdfTemplate, actor: &str) -> Result<PdfTemplate, AppError>`
    → resolve the active row for `kind` via `get_active_template`, then
    call `update_template(db_path, active.id, input, actor)`.
  - `pub fn reset_to_builtin(db_path: &Path, kind: &str, actor: &str) -> Result<PdfTemplate, AppError>`
    → resolve the kind's *built-in* row (not necessarily the active one
    — query by `kind` and `is_builtin = 1`, add a small repo helper
    `find_builtin(connection, kind)` if `find_active` doesn't cover it)
    and call `reset_template_to_builtin(db_path, builtin.id, actor)`.
  - `list` keeps its name and signature unchanged (`Vec<PdfTemplate>`
    out) — only its body changes (drop the synthesis, call
    `ensure_builtin_rows` + `pdf_template_repo::all`).
  Task 4 deletes `get`/`save`/`reset_to_builtin` (and `find_builtin` if
  added) in the same commit that removes their last callers.

- [ ] **Step 4: Run tests to verify they pass**

Run: `cargo test --lib pdf_template_tests -- --nocapture`
Expected: PASS, all 8 tests.

- [ ] **Step 5: Run the whole backend suite**

Run: `cargo test --lib`
Expected: PASS (confirms nothing else referenced the removed `find`/
`save`/kind-keyed repo functions outside this file — if something does,
fix the call site now).

- [ ] **Step 6: Commit**

```bash
git add src-tauri/src/services/pdf_template_service.rs src-tauri/src/services/pdf_template_service/pdf_template_tests.rs
git commit -m "feat(pdf-templates): multi-template CRUD, activate, duplicate, import/export, reload"
```

---

## Task 4: Commands, Axum dispatch, auth wiring

**Files:**
- Modify: `src-tauri/src/commands/pdf.rs`
- Modify: `src-tauri/src/lib.rs`
- Modify: `src-tauri/src/server/dispatch.rs`
- Modify: `src-tauri/src/auth.rs`
- Modify: `src-tauri/src/auth/permissions.rs`

**Interfaces:**
- Consumes: Task 3's service functions verbatim.
- Produces (for Task 6): the command names the frontend's `apiCall`
  targets — `list_templates`, `get_template`, `get_active_template`,
  `create_template`, `update_template`, `duplicate_template`,
  `delete_template`, `set_active_template`, `reset_template_to_builtin`,
  `import_template_json`, `export_template_json`,
  `reload_builtin_templates` — plus the unchanged `save_pdf_bytes`/
  `save_pdf_and_open`.

- [ ] **Step 1: Rewrite `commands/pdf.rs`**

Remove `list_pdf_templates`, `get_pdf_template`, `save_pdf_template`,
`reset_pdf_template`. Add one `#[tauri::command]` per new service
function, following the existing pattern exactly (`list_templates`/
`get_template`/`get_active_template` call `auth::require_any(&state,
&auth::ALL_ROLES)` like today's reads; the other eight call
`auth::require_with(&state, &auth::ADMIN_ONLY, "manage_settings")` like
today's `save_pdf_template`). Keep `save_pdf_bytes`/`save_pdf_and_open`
untouched. Now that this is the last caller, also delete
`pdf_template_service::get`/`save`/`reset_to_builtin` — the
compatibility wrappers Task 3 kept so the crate could compile one task
at a time. `list` keeps its name (Task 3 only changed its body).

- [ ] **Step 2: Update `lib.rs`**

Change the `use crate::commands::pdf::{ ... };` import list and the
`tauri::generate_handler![ ... ]` list to the new command names (remove
the four old ones, add the twelve new ones — `save_pdf_bytes`/
`save_pdf_and_open` stay).

- [ ] **Step 3: Update `server/dispatch.rs`**

Replace the four existing `"list_pdf_templates" | "get_pdf_template" |
"save_pdf_template" | "reset_pdf_template"` match arms with twelve arms
calling the Task 3 functions, using the same `arg_i64`/`arg_string`/
`parse` helpers already used elsewhere in this file (e.g.
`"get_template" => ok(pdf_template_service::get_template(db,
arg_i64(&args, "id")?))`, `"create_template" =>
ok(pdf_template_service::create_template(db, parse(&args)?,
&user.username))`).

- [ ] **Step 4: Update `auth.rs::capabilities_for`**

Replace the line `| "list_pdf_templates" | "save_pdf_template" |
"reset_pdf_template" | "set_pdf_engine" | "list_pdf_engines"` (and the
separate `"get_pdf_template"` entry a few lines below it) with the new
command names, all still `&ADMIN_ONLY` for the nine admin-only ones;
`list_templates`/`get_template`/`get_active_template` join whatever
`&ALL_ROLES`-equivalent set `get_pdf_template` was in today (same line
as `get_current_shift`/`get_shift_state`/etc. — check that constant's
exact name before editing, it's whatever `get_pdf_template` resolves to
today).

Update the two existing tests referencing the old names (line ~387:
`capabilities_for("list_pdf_templates")`) to the new command name
(`capabilities_for("list_templates")`), same expected value.

- [ ] **Step 5: Update `auth/permissions.rs::permission_for`**

Replace `"set_pdf_engine" | "save_pdf_template" | "reset_pdf_template"`
with `"set_pdf_engine" | "create_template" | "update_template" |
"duplicate_template" | "delete_template" | "set_active_template" |
"reset_template_to_builtin" | "import_template_json" |
"reload_builtin_templates"`, same `=> "manage_settings"` arm.

- [ ] **Step 6: Run the auth/permission invariant tests**

Run: `cargo test --lib auth:: permission`
Expected: PASS — in particular whatever test asserts
`role_default_permissions` matches every wired permission's command
reachability (CLAUDE.md's "seed = today's behaviour" test) must still
pass with the new command names.

- [ ] **Step 7: Full backend build + test**

Run: `cargo check && cargo test --lib`
Expected: PASS, no warnings about unused old command names.

- [ ] **Step 8: Commit**

```bash
git add src-tauri/src/commands/pdf.rs src-tauri/src/lib.rs src-tauri/src/server/dispatch.rs src-tauri/src/auth.rs src-tauri/src/auth/permissions.rs
git commit -m "feat(pdf-templates): expose multi-template commands over Tauri and HTTP"
```

---

## Task 5: Frontend render pipeline — plugin map fix + active lookup

**Files:**
- Modify: `src/shared/lib/pdf.ts`

**Interfaces:**
- Produces: `pdfmePluginMap(schemas)` returning the full plugin
  dictionary (consumed by Task 8's Designer, Task 8's Viewer/preview,
  and `generatePdfBytes` itself); `renderAndSavePdf` now calls
  `/get_active_template` instead of `/get_pdf_template`.

- [ ] **Step 1: Write a unit test for the plugin map**

Add (or create) `src/shared/lib/pdf.test.ts`:

```ts
import { describe, expect, it } from "vitest";
import * as schemas from "@pdfme/schemas";
import { pdfmePluginMap } from "./pdf";

describe("pdfmePluginMap", () => {
  it("registers every non-barcode pdfme schema plugin plus every barcode symbology", () => {
    const map = pdfmePluginMap(schemas);
    for (const key of [
      "text", "image", "line", "rectangle", "ellipse", "svg", "table",
      "list", "multiVariableText", "radioGroup", "select", "signature",
      "date", "dateTime", "time", "checkbox", "circleMark",
    ]) expect(map[key]).toBeDefined();
    for (const key of Object.keys(schemas.barcodes)) {
      expect(map[key]).toBeDefined();
    }
  });
});
```

(If this repo has no `vitest`/test runner wired for `src/shared/lib`,
check `package.json`'s test script before adding one — use whatever
runner the project already has; skip adding a new one.)

- [ ] **Step 2: Run it to verify it fails**

Run: `pnpm test pdf.test.ts` (or the project's actual test command)
Expected: FAIL — most keys undefined.

- [ ] **Step 3: Implement the plugin map and the unknown-schema filter**

```ts
export function pdfmePluginMap(plugins: typeof import("@pdfme/schemas")) {
  return {
    text: plugins.text,
    image: plugins.image,
    line: plugins.line,
    rectangle: plugins.rectangle,
    ellipse: plugins.ellipse,
    svg: plugins.svg,
    table: plugins.table,
    list: plugins.list,
    multiVariableText: plugins.multiVariableText,
    radioGroup: plugins.radioGroup,
    select: plugins.select,
    signature: plugins.signature,
    date: plugins.date,
    dateTime: plugins.dateTime,
    time: plugins.time,
    checkbox: plugins.checkbox,
    circleMark: plugins.circleMark,
    ...plugins.barcodes,
  };
}
```

In `generatePdfBytes`, before calling `generate(...)`, strip any schema
entry whose `type` has no key in the plugin map (so an older/foreign
template never throws instead of rendering what it can):

```ts
function withKnownSchemasOnly(template: Template, pluginKeys: Set<string>): Template {
  return {
    ...template,
    schemas: template.schemas.map((page) =>
      page.filter((field) => pluginKeys.has(field.type)),
    ),
  };
}
```

Call it on `ready.template` inside `generatePdfBytes` right before
`generate({...})`, using `Object.keys(pdfmePluginMap(schemas))` as the
key set.

In `renderAndSavePdf`, change the template fetch from
`apiCall("GET", "/get_pdf_template", { kind }, templateSchema)` to
`apiCall("GET", "/get_active_template", { kind }, templateSchema)`.

- [ ] **Step 4: Run it to verify it passes**

Run: `pnpm test pdf.test.ts`
Expected: PASS.

- [ ] **Step 5: Type-check**

Run: `pnpm tsc --noEmit`
Expected: PASS.

- [ ] **Step 6: Commit**

```bash
git add src/shared/lib/pdf.ts src/shared/lib/pdf.test.ts
git commit -m "fix(pdf): register every pdfme plugin and skip unknown schema types"
```

---

## Task 6: Frontend data layer — schema, API, hooks

**Files:**
- Modify: `src/features/settings/schemas/pdfTemplateSchema.ts`
- Modify: `src/features/settings/api/pdfTemplateApi.ts`
- Modify: `src/features/settings/hooks/usePdfTemplates.ts`

**Interfaces:**
- Consumes: Task 4's command names.
- Produces (for Tasks 7–8): `pdfTemplateSchema` (now with `isActive`),
  `createPdfTemplateSchema`, `duplicatePdfTemplateSchema`; API functions
  `listTemplates`, `getTemplate(id)`, `getActiveTemplate(kind)`,
  `createTemplate`, `updateTemplate(id, input)`,
  `duplicateTemplate(id, newName)`, `deleteTemplate(id)`,
  `setActiveTemplate(id)`, `resetTemplateToBuiltin(id)`,
  `importTemplateJson(input)`, `exportTemplateJson(id)`,
  `reloadBuiltinTemplates()`; hooks `useTemplates()`,
  `useTemplate(id)`, `useCreateTemplate()`, `useUpdateTemplate()`,
  `useDuplicateTemplate()`, `useDeleteTemplate()`,
  `useSetActiveTemplate()`, `useResetTemplateToBuiltin()`,
  `useImportTemplateJson()`, `useReloadBuiltinTemplates()`.

- [ ] **Step 1: Update `pdfTemplateSchema.ts`**

Add `isActive: z.boolean()` to `pdfTemplateSchema`. Add:

```ts
export const createPdfTemplateSchema = z.object({
  kind: z.string().min(1),
  name: z.string().trim().min(1).max(120),
  paperWidthMm: z.number().positive(),
  paperHeightMm: z.number().positive(),
  templateJson: z.string().min(1),
});
export const duplicatePdfTemplateSchema = z.object({
  newName: z.string().trim().min(1).max(120),
});
export type CreatePdfTemplateInput = z.infer<typeof createPdfTemplateSchema>;
export type DuplicatePdfTemplateInput = z.infer<typeof duplicatePdfTemplateSchema>;
```

`savePdfTemplateSchema` (existing) keeps its shape — it's now
`update_template`'s input.

- [ ] **Step 2: Rewrite `pdfTemplateApi.ts`**

Replace the four old functions with:

```ts
listTemplates(): Promise<PdfTemplate[]>                                        // GET /list_templates
getTemplate(id: number): Promise<PdfTemplate>                                  // GET /get_template {id}
getActiveTemplate(kind: string): Promise<PdfTemplate>                          // GET /get_active_template {kind}
createTemplate(input: CreatePdfTemplateInput): Promise<PdfTemplate>            // POST /create_template
updateTemplate(id: number, input: SavePdfTemplateInput): Promise<PdfTemplate>  // POST /update_template {id, input}
duplicateTemplate(id: number, input: DuplicatePdfTemplateInput): Promise<PdfTemplate> // POST /duplicate_template {id, input}
deleteTemplate(id: number): Promise<void>                                      // POST /delete_template {id}
setActiveTemplate(id: number): Promise<PdfTemplate>                            // POST /set_active_template {id}
resetTemplateToBuiltin(id: number): Promise<PdfTemplate>                       // POST /reset_template_to_builtin {id}
importTemplateJson(input: CreatePdfTemplateInput): Promise<PdfTemplate>        // POST /import_template_json
exportTemplateJson(id: number): Promise<string>                                // GET /export_template_json {id}
reloadBuiltinTemplates(): Promise<number>                                      // POST /reload_builtin_templates
```

Keep `getPdfEngine`/`listPdfEngines`/`setPdfEngine` untouched (Task
unaffected — those commands are not renamed).

- [ ] **Step 3: Rewrite `usePdfTemplates.ts`**

`KEY = ["pdf-templates"]` stays the list's query key; add
`["pdf-templates", id]` for single-template reads. Every mutation hook
invalidates `KEY` on success (the design's "Invalidate `["pdf-
templates"]` after any save/activate/reset" rule) — follow the existing
`useSavePdfTemplate`/`useResetPdfTemplate` shape for each new hook
(`mutationFn` + `onSuccess: invalidate`). `useTemplates()` replaces
`usePdfTemplates()` (same query, renamed for clarity — update its one
call site, `PrintTemplatesTab.tsx`, in Task 7). `useTemplate(id)`
mirrors the old `usePdfTemplate(kind)` but keyed by numeric id and
`enabled: typeof id === "number"`.

- [ ] **Step 4: Type-check**

Run: `pnpm tsc --noEmit`
Expected: fails only inside `PrintTemplatesTab.tsx`/
`PrintTemplateActions.tsx`/`usePdfTemplateDraft.ts`/
`PdfTemplateEditorPage.tsx` (not yet updated — confirms this task's
files are internally consistent before Tasks 7–8 touch their callers).

- [ ] **Step 5: Commit**

```bash
git add src/features/settings/schemas/pdfTemplateSchema.ts src/features/settings/api/pdfTemplateApi.ts src/features/settings/hooks/usePdfTemplates.ts
git commit -m "feat(pdf-templates): frontend data layer for multi-template commands"
```

---

## Task 7: Template Studio list page + routing

**Files:**
- Create: `src/features/settings/TemplateStudioListPage.tsx`
- Create: `src/features/settings/components/NewTemplateDialog.tsx`
- Create: `src/features/settings/components/ImportTemplateDialog.tsx`
- Modify: `src/features/settings/components/PrintTemplateActions.tsx`
  (rename usage in place — becomes the per-row action menu; keep the
  file name since it's still "actions for one row")
- Delete: `src/features/settings/components/PrintTemplatesTab.tsx`
- Modify: `src/features/settings/settings-tabs.tsx`
- Modify: `src/app/router.tsx`

**Interfaces:**
- Consumes: Task 6's hooks.
- Produces (for Task 8): nothing new — Task 8's editor is reached via
  `navigate(`/settings/templates/${id}`)` from this page's row actions
  and from `NewTemplateDialog`'s/`ImportTemplateDialog`'s `onSuccess`.

- [ ] **Step 1: Add the dedicated routes in `router.tsx`**

Add, as a sibling of the existing `"settings/templates/:kind/edit"`
entry (replace that entry's path, see Step 4):

```tsx
const TemplateStudioListPage = lazyWithRetry(
  () => import("@/features/settings/TemplateStudioListPage"),
);
```
and in the route children array:
```tsx
{ path: "settings/templates", element: withSuspense(<TemplateStudioListPage />) },
{ path: "settings/templates/:id", element: withSuspense(<PdfTemplateEditorPage />) },
```

React Router v6 ranks a literal path segment (`templates`) above a
dynamic one (`:tab`) at the same depth, so `"settings/templates"`
resolves to `TemplateStudioListPage`, not `SettingsPage` via
`"settings/:tab"` — verified in Step 6.

- [ ] **Step 2: Point the Settings rail at the new page**

In `settings-tabs.tsx`, replace the `templates` tab's content
(`<PrintTemplatesTab />`) with a tiny redirect so the rail entry stays
discoverable: `<Navigate to="/settings/templates" replace />` (import
`Navigate` from `react-router-dom`). Remove the now-unused
`PrintTemplatesTab` import.

- [ ] **Step 3: Build `TemplateStudioListPage.tsx`**

`useTemplates()` → group by `kind` (using the service's `KINDS` display
names — expose them to the frontend via the existing `name` field on
each row, since every kind always has ≥1 row after Task 3's seeding;
group key = `kind`, group label = the active (or first) row's `kind`
formatted, or simply the built-in row's `name`). Filter out
`HIDDEN_TEMPLATE_KINDS` exactly as `PrintTemplatesTab` did. Render one
card per kind (reusing `Card`/`CardHeader`/`CardContent` as
`PrintTemplatesTab` did) listing its templates in a `DataTable` with
columns: name, paper (`paperLabel`, from `pdfTemplatePaper.ts`,
unchanged), badges (`Built-in`/`Custom` from `isBuiltin`, `Active` from
`isActive`), `updatedAt`, and a `PrintTemplateActions` cell. Page header
actions: "New Template" (opens `NewTemplateDialog`) and "Import JSON"
(opens `ImportTemplateDialog`); page-level "Reload built-in templates"
button behind an `AlertDialog` confirm reading "This resets every
built-in template's content back to its shipped layout. Custom
templates are never touched." (per the design's Q2 decision), wired to
`useReloadBuiltinTemplates()`.

- [ ] **Step 4: Build `NewTemplateDialog.tsx`**

Form fields: kind (`<Select>` over the kinds `useTemplates()` already
returned, deduplicated), name, paper preset (`PAPER_PRESETS`, disabled/
locked to 80×that-kind's-height when the chosen kind is in
`HIDDEN_TEMPLATE_KINDS`... actually those are excluded from the list
entirely per Task 3's filter — so this dialog only ever offers A4/A5/
Letter kinds, meaning the "blank or duplicate an existing one" choice is
between: duplicate the chosen kind's current active template's JSON, or
start from its pure built-in JSON (**decided**, per the design's
builder note: default to the kind's built-in JSON when "blank" is
picked). On submit, call `useCreateTemplate()` (or
`useDuplicateTemplate()` when "duplicate active" is picked) then
`navigate` to the new template's editor route.

- [ ] **Step 5: Build `ImportTemplateDialog.tsx`**

A `<textarea>`/file-picker for raw JSON, a kind `<Select>`, name/paper
fields; on submit, `JSON.parse` client-side first (friendly inline error
on bad JSON before even calling the API), then
`useImportTemplateJson()`; on success, close and `navigate` to the new
template's editor route.

- [ ] **Step 5a: Rewrite `PrintTemplateActions.tsx` for by-id rows**

Replace its body (it currently downloads JSON as "Duplicate" and resets
by `kind`) with, per row:
- **Edit** (`Pencil`): `navigate(`/settings/templates/${template.id}`)`.
- **Duplicate** (`Copy`): opens a small inline prompt/dialog for the new
  name, then calls `useDuplicateTemplate().mutate({id: template.id,
  input: {newName}})`; on success `navigate` to the new row's editor.
- **Set Active**: a button, disabled with a "Active" badge in its place
  when `template.isActive`; otherwise calls `useSetActiveTemplate()
  .mutate(template.id)`.
- **Reset to built-in** (`RotateCcw`, same confirm `AlertDialog` as
  today): rendered only when `template.isBuiltin`; calls
  `useResetTemplateToBuiltin().mutate(template.id)`.
- **Export JSON**: downloads `exportTemplateJson(template.id)`'s result
  as `${template.kind}-${template.id}.json` (reuse the existing
  `downloadTemplateCopy`-style blob helper, fed the exported string
  instead of `template.templateJson` directly).
- **Delete** (admin only, trash icon): rendered only when
  `!template.isBuiltin`; disabled with a tooltip ("Make another template
  active first") when `template.isActive`; otherwise
  `useDeleteTemplate().mutate(template.id)` behind a destructive confirm
  `AlertDialog`.

- [ ] **Step 6: Manual check — route resolution**

Run the dev server, log in as admin, navigate to `/settings/templates`
directly (typed in the address bar / via `navigate`) and separately via
Settings → the "Print Templates" rail entry. Paste: which component
rendered in each case (confirms Step 1's routing claim holds, not just
in theory).

- [ ] **Step 7: Type-check**

Run: `pnpm tsc --noEmit`
Expected: fails only inside `usePdfTemplateDraft.ts`/
`PdfTemplateEditorPage.tsx` — the same pre-existing failures Task 6
Step 4 documented, not yet fixed until Task 8. No *new* failures should
appear in any file this task touched (`TemplateStudioListPage.tsx`,
`NewTemplateDialog.tsx`, `ImportTemplateDialog.tsx`,
`PrintTemplateActions.tsx`, `settings-tabs.tsx`, `router.tsx`) — if one
does, fix it before moving on.

- [ ] **Step 8: Commit**

```bash
git add src/features/settings/TemplateStudioListPage.tsx src/features/settings/components/NewTemplateDialog.tsx src/features/settings/components/ImportTemplateDialog.tsx src/features/settings/components/PrintTemplateActions.tsx src/features/settings/settings-tabs.tsx src/app/router.tsx
git rm src/features/settings/components/PrintTemplatesTab.tsx
git commit -m "feat(pdf-templates): Template Studio list page with new/import/reload"
```

---

## Task 8: Full-screen editor rewrite

**Files:**
- Modify: `src/features/settings/PdfTemplateEditorPage.tsx`
- Modify: `src/features/settings/hooks/usePdfTemplateDraft.ts`
- Modify: `src/features/settings/components/PdfTemplateEditorHeader.tsx`
- Modify: `src/features/settings/components/PdfTemplateDesigner.tsx`
- Modify: `src/features/settings/components/PdfTemplatePreview.tsx`
- Modify: `src/features/settings/components/PdfTemplateSamplePanel.tsx`

**Interfaces:**
- Consumes: Task 6's `useTemplate(id)`, `useUpdateTemplate()`,
  `useDuplicateTemplate()`, `useSetActiveTemplate()`,
  `useResetTemplateToBuiltin()`; Task 5's `pdfmePluginMap`.
- Produces: nothing further downstream — this is the leaf page.

- [ ] **Step 1: Rewrite `usePdfTemplateDraft.ts` to be id-based**

Same shape as today (`query`, `draft`, `setDraft`, `name`, `setName`,
`paper`, `fields`, `inputs`, `sample`, `builtinSample`, `dirty`,
`downloading`, `saving`, `updateSample`, `setPaperSize`,
`applyPaperPreset`, `downloadSample`, `persist`), but:
- `usePdfTemplateDraft(id: number)` calls `useTemplate(id)` instead of
  `usePdfTemplate(kind)`.
- `persist()` calls `useUpdateTemplate().mutate({id, input})` instead of
  save-by-kind.
- Add `saveAs(newName: string)`: calls `useDuplicateTemplate().mutate
  ({id, input: {newName}})`, then on success `navigate`s to
  `/settings/templates/${result.id}`.
- Add `activate()`: `useSetActiveTemplate().mutate(id)`, toast on
  success/error.
- Add `resetToBuiltin()`: `useResetTemplateToBuiltin().mutate(id)`
  **only enabled when `query.data?.isBuiltin`** — gate the button in
  the header (Step 3), not just the hook.
- Add `widthWarning: boolean` — true when the loaded record's kind is
  an 80mm kind (reuse `HIDDEN_TEMPLATE_KINDS`... no, those are the
  excluded-from-Studio thermal kinds; 80mm *pdfme* kinds like
  `iv_order_80mm`/`walkin_lab_receipt_80mm` are not in that list and ARE
  edited here — detect "80mm kind" as `paper.width === 80`) **and** the
  in-progress `paper.width` edit differs from the loaded record's
  original width. Surface this as a derived boolean the header reads to
  show its warning badge (Step 3) — do not block the edit, only warn.

- [ ] **Step 2: Add a template-validity guard**

Add a pure function (co-locate in `usePdfTemplateDraft.ts` or a small
new `src/features/settings/lib/templateValidity.ts`):

```ts
export function isDesignerSafeTemplate(value: unknown): value is Template {
  if (typeof value !== "object" || value === null) return false;
  const candidate = value as Record<string, unknown>;
  return (
    "basePdf" in candidate &&
    Array.isArray(candidate.schemas) &&
    candidate.schemas.length > 0
  );
}
```

`usePdfTemplateDraft`'s effect that parses `record.templateJson` now
also runs `isDesignerSafeTemplate(parsed)`; on failure it sets an
`invalid: true` flag (returned from the hook) instead of setting
`draft`, so `draft` stays `null` and nothing is handed to the Designer.

- [ ] **Step 3: Update `PdfTemplateEditorHeader.tsx`**

Add props/buttons: `onSaveAs(name: string)` (small inline dialog/
popover asking for the new name before calling), `onActivate` (only
enabled when `!isActive`; shows "Active" as a disabled badge when
already active), `onReset` (only rendered when `isBuiltin`), `onClose`
(`navigate("/settings/templates")`). Width field: when `widthWarning` is
true, render an inline `Alert`/`Badge` ("Changing an 80mm template's
width may break the printed layout") next to the width input instead of
blocking it — matches the design's "no silent change" requirement
without a hard lock.

- [ ] **Step 4: Update `PdfTemplateEditorPage.tsx`**

Route param changes from `kind` to `id` (`useParams<{ id: string }>()`,
`Number(id)`). When `editor.invalid` (from Step 2) is true, render the
`EmptyState` "This template is invalid — fix or reset" with a "Reset to
built-in" button (visible only if `editor.query.data?.isBuiltin`) and a
"Delete" button otherwise (if `!isBuiltin`), instead of mounting
`<Designer>`. Everything else (the Designer/Preview tabs) stays as
today, wired to the renamed hook fields.

- [ ] **Step 5: Add the preview-crash guard**

In `PdfTemplateSamplePanel`'s consumer (`PdfTemplatePreview.tsx`), wrap
the `generatePdfBytes` call in try/catch; on failure render an inline
error state ("Preview failed — fix the template or try different sample
data") instead of leaving the panel blank. Add a minimal test (same
runner as Task 5) asserting that a template missing a referenced font/
invalid schema still resolves to the error state rather than throwing
out of the component.

- [ ] **Step 6: Add the save-race guard**

In `PdfTemplateEditorHeader.tsx`, disable the Save button while
`editor.saving` is true (prop already named `saving` today — confirm
it's actually wired to `disabled`, since this is one of the four Part D
bugs; if it's missing, add it).

- [ ] **Step 7: Manual verification — Part E evidence, steps 2–5**

With the dev server running and logged in as admin:
1. Duplicate "Prescription A4" → rename → move a field, add a QR field
   (now available per Task 5) → Save → reopen → persists. Paste the
   row's `name`, `isBuiltin`, `isActive` from the Studio list / a quick
   `sqlite3` query against `pdf_templates`.
2. Set Active on it → open a prescription PDF from the app → confirm
   the new layout is used. Paste a screenshot description or the
   rendered field positions.
3. Edit `token_80mm`'s built-in row directly: change a label text, Save
   → print/preview a token slip → confirm the label changed. Paste.
4. Reset `token_80mm` to built-in → confirm the row's `template_json`
   matches the shipped JSON again. Paste.

- [ ] **Step 8: Type-check and existing test suite**

Run: `pnpm tsc --noEmit && pnpm test` (whatever the project's unit-test
command is) and `cargo test --lib` once more end to end.
Expected: all PASS.

- [ ] **Step 9: Commit**

```bash
git add src/features/settings/PdfTemplateEditorPage.tsx src/features/settings/hooks/usePdfTemplateDraft.ts src/features/settings/components/PdfTemplateEditorHeader.tsx src/features/settings/components/PdfTemplateDesigner.tsx src/features/settings/components/PdfTemplatePreview.tsx src/features/settings/components/PdfTemplateSamplePanel.tsx
git commit -m "feat(pdf-templates): full-screen editor with save-as, activate, reset, guards"
```

---

## Task 9: Final verification pass

**Files:** none (verification only).

- [ ] **Step 1: Full backend check**

Run: `cargo test --lib && cargo clippy --all-targets -- -D warnings`
Expected: PASS, paste the summary line (test count, clippy clean).

- [ ] **Step 2: Full frontend check**

Run: `pnpm tsc --noEmit && pnpm build`
Expected: PASS, paste the build output's final lines.

- [ ] **Step 3: `flutter analyze` sanity check**

Run: `cd flutter-app && flutter analyze`
Expected: PASS — this feature touches no Dart files, so this just
confirms the branch didn't break Flutter by accident.

- [ ] **Step 4: Paste the six remaining Part E evidence items not
  already captured in Task 8 Step 7**

1. List page: paste every kind with its Active badge from
   `/settings/templates`.
2. Paste the full plugin map's key list from a console log or the test
   in Task 5, and a screenshot/description confirming a QR field
   renders both in the Designer canvas and in a generated PDF.
3. Confirm `cargo test`, `pnpm tsc --noEmit` and `flutter analyze` are
   all clean in one place (cross-reference Steps 1–3 above).

- [ ] **Step 5: Hand off**

No commit for this task (verification-only) — reference the evidence in
the PR/branch summary instead.
