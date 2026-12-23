# PDF Template Studio — design

## Intent and why

Settings → Templates lets admins override the pdfme layout per PDF kind
(prescription, lab report, invoices, slips…), but today it's one row per
kind: no history, no drafts, no way to try an alternative layout before
switching to it, and the Designer only registers five of pdfme's thirteen
schema plugins, so table and QR/barcode fields in a template can't be
added or edited. Staff asking "why can't I move this box" or "where's the
QR tool" are running into that plugin gap, not a UI bug.

This turns the screen into a real Template Studio: a list of templates
per kind (built-in + any number of custom), a full-screen editor with
every pdfme plugin wired in, a sample-data preview, and an explicit
Activate step so a new layout is tried before it goes live.

## Goals

- Fix the editor so every pdfme schema type (table, QR, list, signature,
  select, radio, date/time, checkbox, circle mark, barcodes) is editable,
  not just text/image/line/rectangle/svg.
- Allow more than one template per kind: duplicate, create new, import
  JSON, and pick which one is active via `is_active` + a partial unique
  index, never a destructive overwrite of the live one.
- Keep 80mm kinds inside the same Designer/Studio, not a separate editor,
  with the paper-width guard the spec asks for.
- Fix the four Part D failure modes (invalid template crash, unknown
  schema type, preview crash, double-save) without a redesign of the
  render pipeline.

## Non-goals

- No change to which kinds render via pdfme vs printpdf (Settings →
  Templates' existing per-kind engine picker, `pdf_template_service::
  set_engine`, is untouched).
- No change to `renderPdf`'s call sites — every feature still calls
  `renderAndSavePdf(kind, data, legacy)`; only what that resolves to
  (lookup by active row instead of unique-kind row) changes.
- No new design system for the pdfme chrome — only scoped CSS on the
  existing wrapper (`.pdfme-designer`), same as today.
- No phone-side work. This is desktop/LAN-browser only, same as the
  current Templates tab.

## Anti-goals (would make this a failure even if it "works")

- A "reload built-ins" that overwrites a custom (`is_builtin = 0`)
  template — built-ins are reseeded from source JSON, customs never are.
- Any path that leaves a kind with zero active templates, or deletes the
  last template of a kind.
- Changing an 80mm template's paper width without the admin explicitly
  seeing and accepting a warning first.
- A broken template (bad JSON / missing `basePdf`) crashing the Designer
  mount instead of showing a recoverable "invalid — fix or reset" state.

## Constraints found in the codebase

- `@pdfme/schemas` 6.2.8 (installed version) has **no** `qrcode` plugin
  export by that name — QR and ten other barcode symbologies live under
  `barcodes.qrcode`, `barcodes.ean13`, etc. (`node -e "require('@pdfme/
  schemas').barcodes"` → `qrcode, japanpost, ean13, ean8, code39, code128,
  nw7, itf14, upca, upce, gs1datamatrix, pdf417`). The plugin map must
  register each of those under its schema `type` key, the same way
  `pdfmePluginMap` already does for `text`/`image`/etc.
- The full plugin surface worth registering: `text, image, line,
  rectangle, ellipse, svg, table, list, multiVariableText, radioGroup,
  select, signature, date, dateTime, time, checkbox, circleMark`, plus
  every `barcodes.*` entry. `builtInPlugins` (just `{ Text }`) is not
  useful here — don't use it.
- `pdf_templates.kind` is `UNIQUE` (migration 016/v22). That's the actual
  reason there's no multi-template concept — not a missing route.
- `renderPdf`/`renderAndSavePdf` (`src/shared/lib/pdf.ts`) call
  `GET /get_pdf_template` by kind and feed the bytes into
  `generatePdfBytes`, which already takes a template object and a plugin
  map — no pipeline change needed, only what `get_pdf_template`/
  `pdf_template_service::get` resolve to.
- Commands are thin wrappers over `pdf_template_service` for both Tauri
  (`commands/pdf.rs`) and Axum, already following "same service, two
  transports" — the new commands follow the identical shape.
- Next migration file is `068_pdf_template_studio.sql`, applied as
  version 72 (067_prescription_drug_purpose_gate.sql is v71 today).

## Approaches considered

1. **Add `is_active` + partial unique index on the existing table**
   (chosen). Minimal schema change, keeps `pdf_templates` as the single
   source for both built-ins-as-rows-only-when-overridden and customs;
   `get_active_template(kind)` replaces `find(kind)` as the one lookup
   `renderPdf` depends on.
2. Split into `pdf_template_kinds` (one row per kind, holds the active
   pointer) + `pdf_template_versions` (many rows). More normalized, but
   doubles the migration/repo surface for no behavior the partial unique
   index doesn't already give, and the spec explicitly asks for the
   `is_active` + partial-unique-index shape. Rejected.
3. Keep one row per kind, model "duplicates" as unsaved client-side
   drafts only. Fails the actual ask (compare a built-in against a
   custom layout before switching) and isn't what's requested. Rejected.

Going with (1), as specified.

## Decided design

### Schema (`068_pdf_template_studio.sql`, v72)

Rebuild `pdf_templates` (new table, copy rows, swap — the repo's existing
pattern for dropping a column-level constraint, e.g. `034_nursing.sql`/
`036_ot.sql`, `foreign_keys=OFF` around it) to drop the column-level
`UNIQUE` on `kind` and add `is_active INTEGER NOT NULL DEFAULT 1`, then:

```sql
CREATE UNIQUE INDEX idx_pdf_templates_active_kind
  ON pdf_templates(kind) WHERE is_active = 1;
```

**Decided (resolves builder-check Q1):** the migration also inserts one
`is_builtin = 1, is_active = 1` row per entry in the service's `KINDS`
list, using each kind's current `builtin_json()`, for every kind that
doesn't already have a saved row. This retires the "virtual row with
`id: 0`" synthesis in `pdf_template_service::builtin()`/`merged()` —
every kind always has at least one real, distinct-id row from this
migration onward, which every new by-id command (`duplicate_template`,
`set_active_template`, `delete_template`, `create_template`) depends on.
`list()`/`get()` simplify to plain reads (no more synthesizing a row),
and Part E's "14 kinds" now means "≥14 rows always present," not
"0 until someone saves" — update any assumption built on the old count.

`template_json` gets the stated validation on every insert/update at the
service layer (`validate()` already does the parse + `schemas` presence
check — extend it to also require `basePdf`).

### Service (`pdf_template_service.rs`)

- `KINDS` (name/paper metadata) unchanged — it's the catalogue of kinds,
  not of templates.
- `list_templates()` → a plain read of every row (all kinds × all
  templates) — no more synthesis, since migration 068 guarantees a real
  row per kind. `get_active_template(kind)` is the new lookup
  `get(kind)`/`renderPdf` resolve through — a plain `WHERE kind = ? AND
  is_active = 1` read, no more "merged with builtin" fallback.
- `get_template(id)`, `create_template(kind, name, paper, json,
  start_from_id?)`, `update_template(id, …)` (bumps `version`),
  `duplicate_template(id, new_name)` (`is_builtin = 0`, copies JSON),
  `delete_template(id)` (refuses `is_builtin = 1` and refuses the last
  template of a kind / the sole active one without a replacement —
  `LAST_TEMPLATE_OF_KIND` / `CANNOT_DELETE_ACTIVE`), `set_active_template
  (id)` (one transaction: clear `is_active` for every other row of that
  kind, set this one — the partial unique index makes a race on this
  impossible to land in a bad state), `reset_template_to_builtin(id)`
  (built-in rows only; re-reads `builtin_json`, bumps version),
  `import_template_json(json) -> validated template`, `export_template_
  json(id) -> String`, `reload_builtin_templates()` (re-seeds every
  `is_builtin = 1` row from source JSON; **never touches `is_builtin = 0`
  rows** — the anti-goal above).

**Decided (resolves builder-check Q2 — editing a built-in in place):**
`update_template(id, …)` on a row that is currently `is_builtin = 1`
**keeps it `is_builtin = 1`** and bumps `version` — it does not fork to a
custom row. This matches the task spec's own Part E steps, which edit
`token_80mm` in place (step 4) as a distinct action from "Reset to
built-in" (step 5, per-template) and from `reload_builtin_templates`
(catalogue-wide). `pdf_template_repo::save`'s current `ON CONFLICT ...
is_builtin = 0` behavior is dropped — the new `update_template` repo call
never changes `is_builtin`; only `duplicate_template`/`create_template`
ever write `is_builtin = 0`. Because of this, `reload_builtin_templates`
is a deliberate, catalogue-wide "discard every built-in's live edits"
action and must say so plainly before running — the Studio list page
gets a confirm dialog on that button ("This resets every built-in
template's content back to its shipped layout. Custom templates are
never touched.") rather than exposing it as a quiet maintenance action.
- 80mm guard: `update_template`/`create_template` take the stated
  width/height; the service doesn't enforce 80mm itself (consistent with
  "no new design-system rule in the backend") — the warning lives in the
  frontend header per Part C. The service does refuse a non-finite/≤0
  size, as today.

### Commands (Tauri `commands/pdf.rs` + Axum, same service, admin-only
except reads which stay `ALL_ROLES` like today's `get_pdf_template`):

`list_templates`, `get_template`, `get_active_template` (kept as the
thing `renderAndSavePdf` calls — same name/shape as today's
`get_pdf_template` so the frontend render path is a one-line swap),
`create_template`, `update_template`, `duplicate_template`,
`delete_template`, `set_active_template`, `reset_template_to_builtin`,
`import_template_json`, `export_template_json`, `reload_builtin_
templates`. `save_pdf_template`/`reset_pdf_template`/`get_pdf_template`
(today's kind-keyed commands) are removed — nothing else in the codebase
calls them besides this feature's own frontend.

**Decided (resolves builder-check Q3 — permission string):** every new
mutating command (`create_template`, `update_template`, `duplicate_
template`, `delete_template`, `set_active_template`, `reset_template_
to_builtin`, `import_template_json`, `reload_builtin_templates`) maps to
the existing `"manage_settings"` permission in `auth::permissions::
permission_for`, exactly like today's `save_pdf_template`/`reset_pdf_
template`/`set_pdf_engine` — no new permission row, no
`role_default_permissions` seed change, consistent with CLAUDE.md
pitfalls 36/48 (role check stays `ADMIN_ONLY`, permission check is
additive on top, same string as the commands they replace). Read-only
commands (`list_templates`, `get_template`, `get_active_template`,
`export_template_json`) stay role-gated only, same as today's
`get_pdf_template`.

### Frontend plugin fix (`src/shared/lib/pdf.ts`)

`pdfmePluginMap` grows to the full set named in Constraints, with each
`barcodes.*` entry spread in under its own key (`qrcode`, `ean13`, …).
Used identically by the Designer, the Viewer (new, for read-only
preview-with-sample-data if ever needed) and `generate()` in
`generatePdfBytes` — one map, three call sites, per the existing
pattern.

### Routes / pages

- `/settings/templates` — list page (replaces today's tab content):
  grouped by kind, each group shows its templates (name, paper size,
  Built-in/Custom badge, Active badge, updated_at) and row actions (Edit,
  Preview, Duplicate, Set Active, Reset to built-in [built-in only],
  Export JSON, Delete [custom only, disabled if it's the only one for
  that kind]). Header actions: New Template (kind + paper size + blank-or-
  duplicate-existing), Import JSON.
- `/settings/templates/:id` (was `/settings/templates/:kind/edit`) —
  full-screen editor, `100vh` minus the app's top bar only (no
  `MainLayout` content padding): name, kind/paper (80mm width locked with
  an inline warning badge if an admin forces it open), Save / Save As /
  Preview / Set Active / Reset to built-in / Close. Center: `<Designer>`
  with the fixed plugin map. Preview drawer: sample-data panel (existing
  `PdfTemplateSamplePanel`, extended so a *custom* template can edit the
  JSON inputs directly, not just the built-in fixture) + `<Viewer>`/
  `generatePdfBytes` render.
- `HIDDEN_TEMPLATE_KINDS` (thermal ESC/POS-only kinds with no pdfme
  template) stays exactly as today — those kinds never appear in the
  Studio's list, same `EmptyState` redirect to Settings → Printing.

### Bug fixes (Part D)

- Mount guard: before constructing `new Designer(...)`, validate the
  template has `basePdf` and a non-empty `schemas` array; on failure
  render `EmptyState` ("This template is invalid — fix or reset") instead
  of letting pdfme throw during mount.
- `generatePdfBytes`/the render path: an unknown schema `type` (one not
  in the plugin map) is filtered out of `schemas` before `generate()`
  rather than thrown — logged once per template per session instead of
  blanking the screen.
- Preview drawer: `generatePdfBytes` call wrapped in try/catch, "Preview
  failed — see details" replaces a blank panel.
- Save: single in-flight mutation (`isPending` disables the Save button);
  the list's query cache gets an optimistic update on
  create/update/duplicate/delete/activate, reconciled by the existing
  TanStack Query invalidation on settlement.

## What's left to the builder

- Exact SQL for the `pdf_templates` rebuild (column drop requires a
  table swap in SQLite; follow the existing rebuild pattern in e.g.
  `034_nursing.sql`/`036_ot.sql` for the `foreign_keys=OFF` + verify
  idiom).
- Exact error codes for the new refusals (`LAST_TEMPLATE_OF_KIND`,
  `CANNOT_DELETE_ACTIVE`, `TEMPLATE_IS_BUILTIN`, etc.) — pick names
  consistent with existing `AppError` usage in this file.
- Whether "New Template" defaults to the kind's live active template's
  JSON or its pure built-in JSON when "blank" is chosen for a kind that
  has no override yet — either is reasonable; keep it simple (built-in
  JSON for that kind, since there's always one).
- Visual styling details for the list/editor header within existing
  shadcn primitives and `PageContainer`/dialog conventions.
- Whether `export_template_json`/`import_template_json` round-trip the
  whole row (name, paper size) or just `template_json` — the verification
  steps in Part E only require the JSON content to survive, so either is
  fine as long as import validates like `create_template`/`update_
  template` do.

## Verification (Part E, to be run by the implementer and pasted as
evidence per the task's EVIDENCE RULE — not skippable)

1. List page: paste the kinds + active badges as rendered.
2. Duplicate "Prescription A4" → rename → move a field, add a QR field →
   Save → reopen → persists; paste the DB row (`name, is_builtin=0,
   is_active`).
3. Set Active → generate a prescription → confirm new layout used; paste.
4. Edit `token_80mm`: change a label, Save → print a token → confirm the
   change is visible; paste.
5. Reset to built-in → row reverts to source JSON; paste.
6. Paste the full plugin list registered; confirm QR renders in both the
   Designer canvas and a generated PDF.
7. `cargo test`, `pnpm tsc --noEmit`, `flutter analyze` all clean (no
   Flutter files touch this feature, so `flutter analyze` is a no-op
   sanity check, not a requirement this feature adds new Dart code).
