# Premium Prescription & Lab Report Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Turn the `prescription_a4` and `lab_report_a4` pdfme templates into content-rich, data-driven documents (QR anti-forgery, allergy/red-flag boxes, medicine purpose/instructions, range bars, critical-value banners, delta-trend flags, patient-friendly interpretations) without hard-coding any clinical text or breaking the existing premium layout.

**Architecture:** Each new block is data-driven: the Rust service assembles a JSON-serialisable payload (extending the existing `PrescriptionPrint` struct and the lab report's `lab-report-input.ts` merge), the pdfme template gains new named schema entries that render only when the field is non-empty, and clinical wording (interpretations, red-flag text) lives exclusively in `lab_test_interpretations` / settings / consult input — never in template JSON. Critical-value detection and the doctor notification reuse the existing `enqueue_and_broadcast` infra; the anti-forgery QR reuses the existing `qrcode` + `ring` dependencies already used by `raast_qr.rs` / `fcm_client.rs`.

**Tech Stack:** Rust (rusqlite, serde, `qrcode`, `ring::hmac`), SQLite migrations, TypeScript (pdfme v6 `Template`/`Schema`, Zod), existing `shared/lib/labReport/` and `shared/lib/prescription/` layout helpers.

**Spec:** The task brief pasted into this session (Parts A–D: prescription content blocks, lab report content blocks, critical values, verification). No separate spec file exists; this plan is the only record — do not summarise it away.

## Global Constraints

- No clinical interpretation text, red-flag wording, or drug indication/instruction copy is ever written into a template JSON file — it comes from `lab_test_interpretations`, `common_drugs`, settings, or the consult's own `red_flags` field.
- No hospital logo/header added to the A4 body; only the existing `showHospitalHeader` toggle element may draw one.
- Source Sans 3 only; no new fonts, no gradients; flag colours stay within the existing gray/amber/red/blue palette already used by `vitalsBox`/`cellFlag`/trend code.
- Existing blocks (vitals strip, advised tests, prior-results trend, developer credit injection) must keep working unchanged — extend, never replace, their rendering paths.
- Every new block renders only when its backing data is non-empty (no empty boxes).
- `lab_test_interpretations` rows render in a report only once `reviewed_at IS NOT NULL` — i.e. only after an explicit medical-director review action, never on the raw (unreviewed) 053 seed.
- Money never reaches a doctor/lab DTO; nothing in this plan adds a price field to a clinical read.
- New migration is `066_premium_documents.sql`, appended after `065_role_change_audit.sql` — never edit a shipped migration.
- `settings` is a flat `key TEXT PRIMARY KEY, value TEXT` table; new keys are inserted with `INSERT OR IGNORE` so a re-run migration never clobbers an admin's edit.

## Review Focus

- **No vitals / no red flags / no allergies for a visit:** the prescription must omit those three boxes entirely, not render them empty — tested in Task 4.
- **A result exactly at a reference boundary (e.g. `max_value` itself) or with `critical_low == critical_high == null`:** must flag as in-range / never-critical, not off-by-one high — tested in Task 7.
- **A test with no prior results, or exactly one prior result:** the trend/delta section must stay silent (delta needs ≥2 points: a "current + 1 prior" comparison, not a 3-point sparkline) rather than crash on an empty/short history — tested in Task 11.
- **An unreviewed interpretation row (the 053 seed, `reviewed_at IS NULL`) for a test that *is* abnormal:** must never appear in "What these results mean" — tested in Task 9.
- **A prescription item with no catalogue match (`drug_id IS NULL`, free-typed medicine):** the Purpose/Instructions columns must render blank, not error or show another drug's text — tested in Task 3.

---

## File Structure

- `src-tauri/src/db/migrations/066_premium_documents.sql` — all new columns + settings keys for this plan.
- `src-tauri/src/services/qr_png.rs` — new: extracted PNG-from-QR-matrix helper (used by `raast_qr.rs` and the new verification QR).
- `src-tauri/src/services/document_verification.rs` — new: `verification_hash(prefix, id) -> String` (HMAC-SHA256, truncated, hex) and `verification_qr(prefix, id) -> Result<String, AppError>`.
- `src-tauri/src/services/raast_qr.rs` — modify: delegate PNG encoding to `qr_png`.
- `src-tauri/src/services/prescription_print.rs` — modify: extend `PrescriptionPrint`/`PrescriptionPrintItem`, add allergy/red-flag/weight-height/visit-type/QR fields.
- `src-tauri/src/services/lab_history.rs` — modify: add `compute_delta_flags`.
- `src-tauri/src/services/lab_service.rs` (or wherever the result-save transition lives) — modify: critical-value detection + notification on `record_lab_result`/status completion.
- `src-tauri/src/services/lab_notifications.rs` — modify: `lab_critical_value` kind, wording, once-per-item guard.
- `src-tauri/src/services/catalog_service/interpretations.rs` — new: `review_lab_interpretation(id)` (admin) + `reviewed_interpretations_for(test_ids)` read used by the report builder.
- `src-tauri/src/models/lab.rs` — modify: `LabReferenceRange` gains `critical_low`/`critical_high`; new `LabInterpretation`, `DeltaFlag`, `LabReportMeta` structs.
- `src-tauri/src/models/consultation.rs` (wherever `Consultation`/`CreateConsultation` live) — modify: add `red_flags`.
- `src-tauri/src/pdf_builtins/prescription_a4.json` — modify: new schema entries (Part A).
- `src-tauri/src/pdf_builtins/lab_report_a4.json` — modify: new schema entries (Part B).
- `scripts/prescription-builtin.mjs`, `scripts/lab-report-builtin.mjs` — modify: regenerate the two JSON files above from source (per existing `generate-pdf-builtins.mjs` pattern) instead of hand-editing JSON.
- `src/shared/lib/prescription/expand.ts` — modify: map new backend fields to template schema values, skip blocks when data is absent.
- `src/features/labs/lib/lab-report-input.ts` — modify: sample/order block, at-a-glance strip, range-bar SVG, interpretation rows, delta flags, method/accreditation footer, QR.
- `src/features/labs/api/labReportApi.ts` — modify: fetch/merge the new backend fields (prior-for-delta, interpretations, critical flags).
- `src/shared/lib/labReport/trend.ts` — modify: add `rangeBarSvg(value, min, max, criticalLow, criticalHigh)` alongside existing sparkline helper.
- `src/features/settings/components/PrescriptionPrintCard.tsx`, a new `LabReportContentCard.tsx` (or extend `PriorResultsCard.tsx`) — modify/new: expose the new settings keys.

## Global Constraints carry into every task below.

---

### Task 1: Migration 066 — schema + settings for premium documents

**Files:**
- Create: `src-tauri/src/db/migrations/066_premium_documents.sql`
- Modify: `src-tauri/src/db/migrations.rs` (register the new migration in the ordered list, following the existing pattern for 065)
- Test: `src-tauri/src/db/migrations.rs` (existing migration-smoke test — find and extend the test that asserts every migration applies cleanly on a fresh DB; also extend the rollback-simulation test noted in the `consult library` section of CLAUDE.md if it enumerates tables/triggers by migration)

**Interfaces:**
- Produces: columns `consultations.red_flags TEXT`, `common_drugs.indication TEXT`, `lab_tests.method TEXT`, `lab_reference_ranges.critical_low REAL`, `lab_reference_ranges.critical_high REAL`; settings keys `prescription.valid_days` (`'30'`), `prescription.default_red_flag_text`, `lab.delta_check_percent` (`'20'`), `lab.delta_check_min_tests` (JSON array string, e.g. `'["CREAT","HGB","K"]'`), `lab.accreditation_text` (`''`), `lab.report_footer_extra` (`''`).

- [ ] **Step 1: Write the migration SQL**

```sql
-- Migration 066: premium prescription + lab report content
ALTER TABLE consultations ADD COLUMN red_flags TEXT;
ALTER TABLE common_drugs ADD COLUMN indication TEXT;
ALTER TABLE lab_tests ADD COLUMN method TEXT;
ALTER TABLE lab_reference_ranges ADD COLUMN critical_low REAL;
ALTER TABLE lab_reference_ranges ADD COLUMN critical_high REAL;

INSERT OR IGNORE INTO settings (key, value) VALUES
  ('prescription.valid_days', '30'),
  ('prescription.default_red_flag_text',
   'If symptoms worsen or you develop difficulty breathing, chest pain, or high fever, return to hospital immediately.'),
  ('lab.delta_check_percent', '20'),
  ('lab.delta_check_min_tests', '["CREAT","HGB","K"]'),
  ('lab.accreditation_text', ''),
  ('lab.report_footer_extra', '');

-- Seed indication for the drugs 056 already gave default_instructions to
-- (join on name; UPDATE does nothing for rows that don't match).
UPDATE common_drugs SET indication = 'Fever / pain' WHERE name IN ('Panadol','Calpol') AND indication IS NULL;
-- (Executor: extend this block, one UPDATE per drug/indication pair, from the
-- same name list 056 seeded — e.g. antibiotics -> 'Antibiotic', antihypertensives
-- -> 'Blood pressure' — using 056's own comments as the source of truth; this
-- seed text, like 053's, is clinical content and must be reviewed before go-live.)
```

- [ ] **Step 2: Register the migration**

Add `066_premium_documents.sql` to the ordered migration list in `migrations.rs` exactly as `065` is registered (same macro/array pattern — read the existing entry for `065` first).

- [ ] **Step 3: Run the migration test suite**

Run: `cargo test --lib migrations -- --nocapture` (adjust to the actual existing test name/module found in Step 1)
Expected: PASS, including on a fresh in-memory DB and the upgrade-from-rollback test.

- [ ] **Step 4: Commit**

```bash
git add src-tauri/src/db/migrations/066_premium_documents.sql src-tauri/src/db/migrations.rs
git commit -m "feat(db): add premium-document columns and settings (migration 066)"
```

---

### Task 2: Shared QR helper + verification hash

**Files:**
- Create: `src-tauri/src/services/qr_png.rs`
- Create: `src-tauri/src/services/document_verification.rs`
- Modify: `src-tauri/src/services/raast_qr.rs` (delegate to `qr_png::to_data_uri`)
- Modify: `src-tauri/src/services/mod.rs` (register the two new modules, following how `raast_qr` is registered)
- Test: `src-tauri/src/services/document_verification_tests.rs` (new, `#[path]`-included the way `prescription_print_tests.rs` is)

**Interfaces:**
- Consumes: nothing new (uses `qrcode::{Color, QrCode}` already in `raast_qr.rs`, and `ring::hmac`).
- Produces: `qr_png::to_data_uri(payload: &str) -> Result<String, AppError>` (the exact body currently inline in `raast_qr::generate_raast_qr`, lines ~113-133); `document_verification::hash(prefix: &str, id: i64) -> String` (12 hex chars); `document_verification::qr(prefix: &str, id: i64) -> Result<String, AppError>` returning a `data:image/png;base64,...` string encoding `"{prefix}:{id}:{hash}"`. Task 3 uses `qr(\"BISMI-RX\", visit_id)`, Task 9 uses `qr(\"BISMI-LAB\", lab_order_id)`.

- [ ] **Step 1: Write the failing test**

```rust
#[test]
fn qr_payload_round_trips_prefix_and_id() {
    let hash1 = document_verification::hash("BISMI-RX", 2210);
    let hash2 = document_verification::hash("BISMI-RX", 2210);
    assert_eq!(hash1, hash2); // deterministic
    assert_ne!(hash1, document_verification::hash("BISMI-RX", 2211)); // id-sensitive
    let qr = document_verification::qr("BISMI-RX", 2210).unwrap();
    assert!(qr.starts_with("data:image/png;base64,"));
}
```

- [ ] **Step 2: Run test to verify it fails**

Run: `cargo test --lib document_verification -- --nocapture`
Expected: FAIL to compile (`document_verification` module not found).

- [ ] **Step 3: Implement**

`qr_png::to_data_uri` is a lift-and-shift of `raast_qr.rs`'s existing pixel-matrix-to-PNG body (same `QUIET_MODULES`/`MODULE_PX`/`encode_png` constants, moved verbatim); `raast_qr::generate_raast_qr` becomes a one-line call to it. `document_verification::hash` uses a fixed, hard-coded application-level HMAC key (`ring::hmac::Key::new(HMAC_SHA256, b"<app-constant, not a secret the user supplies>")`) over `format!("{prefix}:{id}")`, hex-encoded and truncated to 12 chars (anti-forgery against casual tampering, not a security boundary — document this in a one-line comment). `qr` formats `"{prefix}:{id}:{hash}"` and calls `qr_png::to_data_uri`.

- [ ] **Step 4: Run test to verify it passes**

Run: `cargo test --lib document_verification -- --nocapture`
Expected: PASS.

- [ ] **Step 5: Run the existing Raast QR tests to confirm no regression**

Run: `cargo test --lib raast_qr`
Expected: PASS (unchanged output after the extraction).

- [ ] **Step 6: Commit**

```bash
git add src-tauri/src/services/qr_png.rs src-tauri/src/services/document_verification.rs src-tauri/src/services/document_verification_tests.rs src-tauri/src/services/raast_qr.rs src-tauri/src/services/mod.rs
git commit -m "feat(reports): extract shared QR PNG helper and add document verification hash"
```

---

### Task 3: Prescription backend — extend `PrescriptionPrint` payload

**Files:**
- Modify: `src-tauri/src/services/prescription_print.rs`
- Modify: `src-tauri/src/models/consultation.rs` (or wherever `Consultation`/`UpdateConsultation`/the consult-save DTO lives — locate via `grep -rn "chief_complaints" src-tauri/src/models`) to carry `red_flags`
- Modify: whatever consult-save command/service writes `consultations` (locate via the same grep on `advice`) to accept and persist `red_flags`
- Test: `src-tauri/src/services/prescription_print_tests.rs` (existing file — extend it)

**Interfaces:**
- Consumes: `document_verification::qr("BISMI-RX", visit_id)` (Task 2); `settings_repo::get(connection, "prescription.default_red_flag_text")` and `"prescription.valid_days"` (existing `settings_repo::get` helper already used on line 106 of `prescription_print.rs`).
- Produces: `PrescriptionPrint` gains `weight_kg: Option<String>`, `height_cm: Option<String>`, `visit_type: Option<String>` (`"opd"`/`"home_visit"`), `allergies: Option<String>` (from `patients.allergies`), `red_flags: Option<String>`, `default_red_flag_text: String`, `valid_days: i64`, `qr_data_uri: Option<String>`. `PrescriptionPrintItem` gains `indication: Option<String>` and `instructions: Option<String>` — note `notes` already exists on the item and is the doctor's own free-text note; `instructions` is the new catalogue-sourced field, do not conflate them. Both are `None` when `drug_id` is `None` or the catalogue row has no `indication`/`default_instructions`.

- [ ] **Step 1: Write the failing tests**

```rust
#[test]
fn item_with_no_drug_match_has_no_indication_or_instructions() {
    // build a visit/prescription with one free-typed item (no drug_id) and assert
    // items[0].indication.is_none() && items[0].instructions.is_none()
}

#[test]
fn item_with_drug_match_carries_indication_and_instructions() {
    // seed a common_drugs row with indication + default_instructions, prescribe it,
    // assert both fields are Some and equal to the seeded values
}

#[test]
fn no_allergies_no_red_flags_yields_none_not_empty_string() {
    // patient.allergies is NULL, consultation.red_flags is NULL
    // assert data.allergies.is_none() && data.red_flags.is_none()
}

#[test]
fn qr_data_uri_is_present_and_scoped_to_this_visit_id() {
    // assert data.qr_data_uri.unwrap().starts_with("data:image/png;base64,")
}
```

- [ ] **Step 2: Run tests to verify they fail**

Run: `cargo test --lib prescription_print -- --nocapture`
Expected: FAIL (fields not found on `PrescriptionPrint`/`PrescriptionPrintItem`).

- [ ] **Step 3: Implement**

In `model()`, join `prescription_items.drug_id -> common_drugs.indication/default_instructions` the same way `generic_name` is already looked up (line 98); read `patient.allergies`/`patient.notes` height-weight is **not** on `Patient` today — read `weight_kg`/`height_cm` from the visit's `patient_vitals` row for this visit (reuse the same `opd_vitals_print` query path that produces `vitals_line`, or add a small accessor there returning the raw weight/height alongside the formatted line — do not duplicate the vitals query). `visit_type` comes from `visits.visit_type` (already read elsewhere per the walk-in-lab/home-visit features). `red_flags` comes from the prescription's consultation row (join on `visit_id`, same visit the prescription belongs to — follow how `diagnosis`/`advice` are already sourced from `detail.prescription`, and if `red_flags` instead lives on `consultations` rather than `prescriptions`, add the one extra lookup via `consultation_repo`). `default_red_flag_text` and `valid_days` are plain `settings_repo::get` reads with the Step-1-seeded defaults as fallback.

- [ ] **Step 4: Run tests to verify they pass**

Run: `cargo test --lib prescription_print -- --nocapture`
Expected: PASS.

- [ ] **Step 5: Commit**

```bash
git add src-tauri/src/services/prescription_print.rs src-tauri/src/services/prescription_print_tests.rs src-tauri/src/models/consultation.rs
git commit -m "feat(prescription): carry allergies, red flags, drug indication/instructions, and verification QR"
```

---

### Task 4: Prescription template — new blocks

**Files:**
- Modify: `scripts/prescription-builtin.mjs` (the generator script — add schema entries here, not by hand-editing the JSON)
- Modify: `src-tauri/src/pdf_builtins/prescription_a4.json` (regenerated output)
- Modify: `src/shared/lib/prescription/expand.ts` (maps `PrescriptionPrint` → template field values per page, following its existing pattern for `vitalsBox`/`vitalsText` conditional inclusion)
- Test: whatever test currently exercises `expand.ts` (locate via `grep -rln "expand" src/shared/lib/prescription/*.test.ts` or the project's test runner config — follow existing naming) — extend it

**Interfaces:**
- Consumes: `PrescriptionPrint`/`PrescriptionPrintItem` from Task 3 (field names above); `document_verification` QR data URI as an `image` schema.
- Produces: new named schema fields (exact names `expand.ts` must populate): `qrCode` (image, top-right of page 1, near `headerRule`), `allergyBox`/`allergyText` (rectangle+text, red-tinted border/fill within the existing palette, only on page 1 when `allergies` or any item has a pregnancy warning), `redFlagBox`/`redFlagText` (amber-tinted, only when `red_flags` is set), `footerRedFlagText` (plain text, always present, content = `default_red_flag_text`), `validityFooter` (text, content = `Valid for {valid_days} days from issue · Not valid without doctor's signature`), `cellPurpose`/`cellInstructions` per medicine row (reuse the existing `rowBand`/`cellNotes` row-repeat mechanism — do not hand-roll a second table).

- [ ] **Step 1: Add the new schema entries to the generator script**

One line heuristic reused from the existing file: amber = `#F59E0B`-family border/`#FFFBEB`-family fill (match whatever `vitalsBox`'s amber-adjacent tone already uses if present, else pick the closest existing amber already in the codebase's Tailwind tokens so no new colour is introduced), red = `#DC2626`-family / `#FEF2F2`-family, consistent with existing `cellFlag` severity colours (check `report_service/lab_table.rs` or `labReport/trend.ts` for the exact hex already in use and reuse it verbatim).

- [ ] **Step 2: Regenerate the built-in JSON**

Run: `node scripts/prescription-builtin.mjs` (or whatever npm script wraps `generate-pdf-builtins.mjs` per CLAUDE.md's "Where to find" table)
Expected: `src-tauri/src/pdf_builtins/prescription_a4.json` changes; diff shows only additive schema entries plus updated `sampledata` covering the new fields (allergies, red flags, indication/instructions on at least one item, a non-empty QR placeholder).

- [ ] **Step 3: Wire `expand.ts`**

Follow the existing conditional-inclusion pattern (`vitalsBox` is only pushed when `vitalsLine` is present) for `allergyBox`/`redFlagBox`; always include `footerRedFlagText` and `validityFooter`; map `cellPurpose`/`cellInstructions` per repeated row exactly as `cellNotes`/`cellGeneric` are mapped today.

- [ ] **Step 4: Write/extend the expand.ts test**

```ts
test("omits allergy and red-flag boxes when both are absent", () => {
  const schemas = expand({ ...basePrescription, allergies: null, redFlags: null, items: [] });
  expect(schemas.flat().find(s => s.name === "allergyBox")).toBeUndefined();
  expect(schemas.flat().find(s => s.name === "redFlagBox")).toBeUndefined();
});

test("includes both boxes and the purpose/instructions columns when present", () => {
  const schemas = expand({ ...basePrescription, allergies: "Penicillin", redFlags: "Fever above 102F",
    items: [{ ...baseItem, indication: "Fever / pain", instructions: "After meals" }] });
  expect(schemas.flat().find(s => s.name === "allergyBox")).toBeDefined();
  expect(schemas.flat().find(s => s.name === "cellPurpose" && s.content === "Fever / pain")).toBeDefined();
});
```

- [ ] **Step 5: Run the test**

Run: `pnpm vitest run <the expand.ts test file>` (or project's actual test command — check `package.json`)
Expected: PASS.

- [ ] **Step 6: Commit**

```bash
git add scripts/prescription-builtin.mjs src-tauri/src/pdf_builtins/prescription_a4.json src/shared/lib/prescription/expand.ts
git commit -m "feat(prescription): add QR, allergy/red-flag boxes, purpose/instructions columns, validity footer"
```

---

### Task 5: Critical-value detection + doctor notification (Part C)

**Files:**
- Modify: `src-tauri/src/models/lab.rs` (`LabReferenceRange` already edited in Task 1 at the SQL level — now add the two Rust fields `critical_low: Option<f64>`, `critical_high: Option<f64>`, and a new `pub is_critical: bool` on `LabOrderItem`, defaulted `false`, `skip_serializing_if` not needed since it's informational for every role)
- Modify: wherever `LabOrderItem`'s `reference_range` is resolved against the patient's gender/age today (`lab_results`-ish module named in `LabOrderItem`'s own doc comment, "filled by lab_results" — locate via `grep -rn "fn resolve_range\|reference_range = " src-tauri/src/services`)
- Modify: `src-tauri/src/services/lab_notifications.rs` (new kind `lab_critical_value`)
- Modify: the result-save/status-completion path already described in CLAUDE.md pitfall 18/31 (`lab_service.rs`'s `create_order_for`/`notifying_when_ready` — add the critical check at the same transition point used for `lab_result_ready_for_doctor`)
- Test: the existing lab-notification test file for that module

**Interfaces:**
- Consumes: `LabReferenceRange.critical_low`/`critical_high` (Task 1); `lab_notifications/doctor.rs`'s existing doctor-lookup-by-visit helper (reused verbatim, per pitfall 31).
- Produces: `is_critical: bool` on `LabOrderItem`, computed as `numeric_value < critical_low || numeric_value > critical_high` when both the value and bound parse, else `false`; notification kind `"lab_critical_value"`, payload `{visit_id, lab_order_id, patient_id, test_name}`, sent once per lab-order-item (guard the same way `lab_result_ready_for_doctor` is sent once per order — check its existing dedupe mechanism and mirror it at the item level, not the order level, since two critical items on one order are two separate events a doctor must not miss).

- [ ] **Step 1: Write the failing tests**

```rust
#[test]
fn value_below_critical_low_flags_is_critical() { /* ALT=120, critical_high=100 -> true */ }

#[test]
fn value_inside_critical_bounds_is_not_critical() { /* value within [critical_low, critical_high] -> false */ }

#[test]
fn null_critical_bounds_never_flag_critical() { /* critical_low/high both NULL -> false regardless of value */ }

#[test]
fn critical_result_notifies_the_visits_doctor_once() {
    // record a critical ALT result, assert exactly one lab_critical_value
    // notification queued for the visit's doctor user; re-saving the same
    // result must not queue a second one
}
```

- [ ] **Step 2: Run tests to verify they fail**

Run: `cargo test --lib lab_service lab_notifications -- --nocapture`
Expected: FAIL (`is_critical` field / `lab_critical_value` kind not found).

- [ ] **Step 3: Implement**

`is_critical` is computed wherever `reference_range` is already resolved for the item (same function, same call site) — add a sibling computation reading `critical_low`/`critical_high` off the resolved `LabReferenceRange`, parsing `result_value` as `f64` the same way the existing LOW/HIGH flag logic already does (reuse that parsing helper, don't duplicate it). The notification fires from the same post-commit, failure-only-logged block that sends `lab_result_ready_for_doctor` (pitfall 18/31): iterate the just-saved item(s), and for each newly-`is_critical` one not already notified (track via a small existence check against `notification_queue.payload` the same way other merge-key dedupe works, or add a boolean column if the codebase's dedupe pattern needs one — follow whatever `lab_result_ready_for_doctor`'s own "once per order" check already does, since the spec says reuse notification infrastructure).

- [ ] **Step 4: Run tests to verify they pass**

Run: `cargo test --lib lab_service lab_notifications -- --nocapture`
Expected: PASS.

- [ ] **Step 5: Commit**

```bash
git add src-tauri/src/models/lab.rs src-tauri/src/services/lab_notifications.rs src-tauri/src/services/lab_service.rs
git commit -m "feat(lab): flag critical reference-range crossings and notify the visit's doctor"
```

---

### Task 6: Reviewed-interpretation gate + admin review action

**Files:**
- Create: `src-tauri/src/services/catalog_service/interpretations.rs`
- Modify: `src-tauri/src/commands/` and `src-tauri/src/server/` (thin command/handler pair for the new admin action, following the existing thin-wrapper pattern any other admin-only command uses)
- Modify: `src-tauri/src/models/lab.rs` (add `LabInterpretation` struct mirroring the 053 table's columns)
- Test: `src-tauri/src/services/catalog_service/interpretations_tests.rs`

**Interfaces:**
- Produces: `interpretations::reviewed_for(connection, test_ids: &[i64]) -> Result<Vec<LabInterpretation>, AppError>` (only `reviewed_at IS NOT NULL` rows); `interpretations::review(connection, id: i64, reviewer_doctor_id: i64) -> Result<(), AppError>` (admin-only at the command layer, stamps `reviewed_at = datetime('now')`), audited the way other admin content edits are audited elsewhere in the codebase (reuse that audit call, don't invent a new log table).

- [ ] **Step 1: Write the failing tests**

```rust
#[test]
fn unreviewed_interpretation_is_excluded_from_reviewed_for() {
    // the raw 053 seed rows (reviewed_at NULL) must not appear
}

#[test]
fn review_then_reviewed_for_includes_it() {
    // call review(), then reviewed_for() returns that row
}
```

- [ ] **Step 2: Run tests to verify they fail**

Run: `cargo test --lib interpretations -- --nocapture`
Expected: FAIL (module doesn't exist).

- [ ] **Step 3: Implement**

Plain SQL per the signatures above; no new permission needed beyond the existing admin-only capability gate (`ADMIN_ONLY` per the role matrix) at the command layer.

- [ ] **Step 4: Run tests to verify they pass**

Run: `cargo test --lib interpretations -- --nocapture`
Expected: PASS.

- [ ] **Step 5: Commit**

```bash
git add src-tauri/src/services/catalog_service/interpretations.rs src-tauri/src/services/catalog_service/interpretations_tests.rs src-tauri/src/models/lab.rs
git commit -m "feat(lab): gate interpretation text behind an explicit admin review action"
```

(Executor note: this task intentionally ships with **zero** reviewed rows in production — Task 1's seed UPDATEs and the 053 seed both leave `reviewed_at NULL`. The "What these results mean" section (Task 9) will render nothing until an admin reviews rows through this new action, which matches the brief's "do not ship before medical director review" instruction. Do not add a bulk "mark all reviewed" shortcut.)

---

### Task 7: `compute_delta_flags`

**Files:**
- Modify: `src-tauri/src/services/lab_history.rs` (or a new sibling file if it's already near its 150-line cap — check first)
- Test: the existing `lab_history` test module

**Interfaces:**
- Consumes: `settings_repo::get(connection, "lab.delta_check_percent")`, `"lab.delta_check_min_tests"` (JSON array of test codes, Task 1); `PriorResult`/`TestHistory` (already defined in `models/lab.rs`).
- Produces: `compute_delta_flags(connection, patient_id: i64, test_codes: &[String], current_results: &HashMap<String, f64>) -> Result<HashMap<String, DeltaFlag>, AppError>`, `DeltaFlag { percent_change: f64, significant: bool }`. `significant` is `true` when `|new - prior| / |prior| * 100 >= delta_check_percent` **and** `prior != 0`; with fewer than 2 data points (no prior, or prior value `0`) the test code is simply absent from the returned map — never a panic.

- [ ] **Step 1: Write the failing tests**

```rust
#[test]
fn large_change_on_a_tracked_test_is_significant() {
    // ALT prior 85 -> current 120, default 20% threshold -> significant == true
}

#[test]
fn small_change_is_not_significant() {
    // prior 85 -> current 90 -> significant == false
}

#[test]
fn test_with_no_prior_result_is_absent_from_the_map() { /* ... */ }

#[test]
fn respects_the_configured_percent_setting() {
    // set lab.delta_check_percent to '50', a 30% change is no longer significant
}
```

- [ ] **Step 2: Run tests to verify they fail**

Run: `cargo test --lib lab_history -- --nocapture`
Expected: FAIL.

- [ ] **Step 3: Implement** per the signature above, reusing `get_lab_history_for_report`'s existing prior-result lookup rather than a second query.

- [ ] **Step 4: Run tests to verify they pass**

Run: `cargo test --lib lab_history -- --nocapture`
Expected: PASS.

- [ ] **Step 5: Commit**

```bash
git add src-tauri/src/services/lab_history.rs
git commit -m "feat(lab): add configurable delta-change flag against the prior result"
```

---

### Task 8: Lab report backend data — sample/order block, critical banner, method, QR

**Files:**
- Modify: `src-tauri/src/services/lab_history.rs` or wherever `get_lab_history_for_report` returns its payload — add the sibling data this template needs: sample type, collection/received/report timestamps, referred-by, method, critical summary.
- Modify: whichever model holds the lab-report Rust-side payload (`LabReportHistory`/`ReportLabHistory` in `models/lab.rs`, extend or add `LabReportMeta`) — the exact shape only matters at the TypeScript boundary (Task 9 consumes it as JSON), so keep this as a flat, serialisable struct.
- Test: extend the same test module as Task 7.

**Interfaces:**
- Produces: a `LabReportMeta` (or equivalent) with `sample_type: Option<String>`, `collected_at/received_at/report_generated_at: Option<String>`, `referred_by: Option<String>` (`"Self"` when the visit has no doctor), `qr_data_uri: String` (Task 2's `qr("BISMI-LAB", lab_order_id)`), plus per-test `method: Option<String>` from `lab_tests.method` and `is_critical`/`critical_low`/`critical_high` already on `LabOrderItem`/`LabReferenceRange` from Tasks 1/5.

- [ ] **Step 1: Write the failing test**

```rust
#[test]
fn report_meta_defaults_referred_by_to_self_for_a_walkin_lab_visit() { /* visit.doctor_id is None -> "Self" */ }

#[test]
fn report_meta_carries_the_order_qr() {
    // starts_with "data:image/png;base64," and the underlying payload decodes
    // to "BISMI-LAB:{lab_order_id}:..."
}
```

- [ ] **Step 2: Run test to verify it fails**

Run: `cargo test --lib lab_history -- --nocapture`
Expected: FAIL.

- [ ] **Step 3: Implement** by extending the existing query/struct that already assembles `LabOrder`/`ReportLabHistory` for the print path — do not add a second DB round trip for data the order read already has (`visit_id`, `doctor_name`, timestamps already exist on `LabOrder`/`visits`).

- [ ] **Step 4: Run test to verify it passes**

Run: `cargo test --lib lab_history -- --nocapture`
Expected: PASS.

- [ ] **Step 5: Commit**

```bash
git add src-tauri/src/services/lab_history.rs src-tauri/src/models/lab.rs
git commit -m "feat(lab): extend report payload with sample/order metadata, method, and verification QR"
```

---

### Task 9: Lab report frontend data merge — at-a-glance, interpretations, delta flags

**Files:**
- Modify: `src/features/labs/lib/lab-report-input.ts`
- Modify: `src/features/labs/api/labReportApi.ts`
- Test: whatever test currently covers `lab-report-input.ts` (follow its existing naming/location)

**Interfaces:**
- Consumes: Task 8's new backend fields; `interpretations::reviewed_for` (Task 6) exposed through a new or existing lab-reads command (`get_lab_interpretations(testIds)` — thin wrapper, admin/lab/doctor-read roles per `LAB_READ_ROLES`); `compute_delta_flags` (Task 7) exposed the same way.
- Produces: an "at-a-glance" object `{ totalTests, abnormalCount, criticalCount, allNormal: boolean }` computed client-side from the already-merged `tests` array (no new backend call needed — it's a fold over existing per-test flags); an `interpretationRows` array (test name, result, short/long meaning, severity), sorted `urgent` first per the spec; a `deltaFlags` map keyed by test code.

- [ ] **Step 1: Write the failing tests**

```ts
test("all-normal report has allNormal true and an empty interpretationRows", () => {
  const input = buildLabReportInput({ ...base, tests: allNormalTests });
  expect(input.atAGlance.allNormal).toBe(true);
  expect(input.interpretationRows).toHaveLength(0);
});

test("abnormal test with a reviewed interpretation appears in interpretationRows, urgent first", () => {
  const input = buildLabReportInput({ ...base, tests: [altHighWithReviewedInterpretation, hgbLowWithReviewedInterpretation] });
  expect(input.interpretationRows[0].severity).toBe("urgent");
});

test("abnormal test with only an unreviewed interpretation is excluded", () => {
  const input = buildLabReportInput({ ...base, tests: [altHighUnreviewedInterpretation] });
  expect(input.interpretationRows).toHaveLength(0);
});

test("delta-significant test is flagged", () => {
  const input = buildLabReportInput({ ...base, tests: [altWithPriorAndDeltaFlag] });
  expect(input.deltaFlags["ALT"]?.significant).toBe(true);
});
```

- [ ] **Step 2: Run tests to verify they fail**

Run: `pnpm vitest run <lab-report-input test file>`
Expected: FAIL.

- [ ] **Step 3: Implement** per the signatures above; the "exclude unreviewed" rule is enforced entirely by Task 6's backend filter — the frontend simply trusts whatever `get_lab_interpretations` returned (never re-filters by severity itself, so there's one source of truth for "reviewed").

- [ ] **Step 4: Run tests to verify they pass**

Run: `pnpm vitest run <lab-report-input test file>`
Expected: PASS.

- [ ] **Step 5: Commit**

```bash
git add src/features/labs/lib/lab-report-input.ts src/features/labs/api/labReportApi.ts
git commit -m "feat(lab-report): add at-a-glance summary, gated interpretations, and delta flags"
```

---

### Task 10: Lab report template — range bars, banner, interpretation section, QR, footer

**Files:**
- Modify: `scripts/lab-report-builtin.mjs`
- Modify: `src-tauri/src/pdf_builtins/lab_report_a4.json` (regenerated)
- Modify: `src/shared/lib/labReport/trend.ts` (new `rangeBarSvg`)
- Modify: `src/shared/lib/labReport/` layout/page-break logic (wherever the per-test row loop lives, next to the existing `cellTrend what pushes the sparkline) to also push the range-bar `svg` schema per numeric row
- Test: the same page-break/layout test file that already exercises this directory (per the `docs/pdf-template-verification.md` procedure referenced in CLAUDE.md)

**Interfaces:**
- Consumes: Task 9's merged input (`refMin`/`refMax`/`criticalLow`/`criticalHigh`/numeric value per test), `atAGlance`, `interpretationRows`, `deltaFlags`, `qr_data_uri`, per-test `method`, settings `lab.accreditation_text`/`lab.report_footer_extra`.
- Produces: new schema names: `atAGlanceBanner`/`atAGlanceText` (rectangle+text, red when `criticalCount > 0`, else gray/green per existing palette); `rangeBar` (svg, gray track + green band + marker, one per numeric row, positioned the same way `cellTrend` already is per row); `calcSuffix` (reuses the existing `cellCalc` "(calc)" element — confirm it already covers this, only add if missing); `interpretationSection` (a repeating text block per `interpretationRows` entry, "⚠ Urgent: " prefix when `severity === "urgent"`); `deltaMarker` (small text/icon next to `cellResult` when `deltaFlags[code]?.significant`); `methodNote`, `accreditationLine`, `footerExtra` (plain text, each only when non-empty); `labQrCode` (image).

- [ ] **Step 1: Add the new schema entries to the generator script**, reusing `trend.ts`'s existing sparkline-to-PNG/SVG conversion approach (the spec warns pdfme's image plugin rejects raw SVG data URIs — "rasterise any trend chart to PNG before embedding it", per CLAUDE.md's pdfme gotcha; `rangeBarSvg` must follow the same rasterise-before-embed path the sparkline already uses, not reintroduce the SVG bug).

- [ ] **Step 2: Regenerate**

Run: `node scripts/lab-report-builtin.mjs`
Expected: diff is additive only; `sampledata` covers an abnormal numeric row, a critical row, an interpretation row, and a delta flag.

- [ ] **Step 3: Wire the per-test row loop** to push `rangeBar` for numeric tests only (never for `positive_negative`/text tests, per pitfall 21 — those keep their existing blank/Expected-Negative reference rendering untouched).

- [ ] **Step 4: Run the layout test**

Run: `pnpm vitest run <labReport layout test file>`
Expected: PASS, including the existing page-break/continuation assertions (Task must not regress those).

- [ ] **Step 5: Commit**

```bash
git add scripts/lab-report-builtin.mjs src-tauri/src/pdf_builtins/lab_report_a4.json src/shared/lib/labReport/
git commit -m "feat(lab-report): add range bars, at-a-glance banner, interpretation section, delta markers, QR"
```

---

### Task 11: Settings UI for the new keys

**Files:**
- Modify: `src/features/settings/components/PrescriptionPrintCard.tsx` (add `prescription.valid_days`, `prescription.default_red_flag_text`)
- Create or modify: a lab-report content settings card (extend `src/features/settings/components/PriorResultsCard.tsx` if it already covers "Settings → Lab", or add a sibling card) for `lab.delta_check_percent`, `lab.delta_check_min_tests`, `lab.accreditation_text`, `lab.report_footer_extra`
- Test: none required beyond existing settings-form patterns (react-hook-form + zodResolver per CLAUDE.md conventions) — manual check is enough; this task has no new business logic.

- [ ] **Step 1: Add the new fields to the existing settings form(s)**, following the project's standard form conventions (label above field, `gap-1.5`, Zod-validated) — no new dialog, these are ordinary settings rows.

- [ ] **Step 2: Run the type check**

Run: `pnpm tsc --noEmit`
Expected: PASS.

- [ ] **Step 3: Commit**

```bash
git add src/features/settings/components/
git commit -m "feat(settings): expose prescription validity/red-flag and lab delta/accreditation settings"
```

---

### Task 12: End-to-end verification (Part D)

**Files:** none new — this task only runs and records evidence, per `superpowers:verification-before-completion`.

- [ ] **Step 1:** Generate a prescription for a visit with complaints, diagnosis, 3 medicines (with indication + instructions from the catalogue), 1 lab test advised, a patient with recorded allergies, and a consultation with `red_flags` set and a follow-up date. Render the PDF and list which named schema blocks appear (`allergyBox`, `redFlagBox`, `cellPurpose`×3, `footerRedFlagText`, `validityFooter`, `qrCode`, `listText`, `followUpText`).

- [ ] **Step 2:** Generate a prescription for a visit with no vitals, no red flags, no allergies, no advised tests. Confirm `vitalsBox`, `allergyBox`, `redFlagBox`, and the investigations section are all absent from the rendered schema list (not present-but-empty).

- [ ] **Step 3:** Using the catalogue/seed data, create a lab order with CBC (HGB = 10.2, prior 11.5; WBC normal) and LFT (ALT = 120, `critical_high` = 100, prior 85). Mark ALT's interpretation row reviewed via Task 6's action. Render the report and record: the at-a-glance strip text, the HGB range-bar's flag, the critical banner text, the ALT interpretation text (prefixed "⚠ Urgent:" if its severity is `urgent`), the ALT trend sparkline, and the delta marker on ALT (120 vs 85 is a 41% change, above the 20% default).

- [ ] **Step 4:** Generate a lab report where every result is within range. Confirm the at-a-glance text reads "All results within reference range" and no `interpretationSection` block is present.

- [ ] **Step 5:** Confirm both PDFs still use Source Sans 3, the 55 mm top reserve on page 1, "Page X of Y" via the existing `staticSchema`/footer mechanism, and no hospital header/logo unless `showHospitalHeader`/`show_hospital_header` is explicitly on.

- [ ] **Step 6:** Confirm the prescription QR decodes to `BISMI-RX:{visit_id}:{hash}` and the lab report QR decodes to `BISMI-LAB:{lab_order_id}:{hash}` (any QR-reading tool/library is fine for this manual check).

- [ ] **Step 7: Run the full check suite**

Run: `cargo test --lib`, `cargo clippy --all-targets -- -D warnings`, `pnpm tsc --noEmit`, `pnpm build`, `(cd flutter-app && flutter analyze)`
Expected: all clean. (Flutter is unaffected by this plan — no phone screen renders either PDF per CLAUDE.md's "Lab mobile parity"/"Documents library" notes — so `flutter analyze` is a regression check only, not expected to need any Flutter changes; if it does need a change, stop and reconsider scope rather than patching it blind.)

- [ ] **Step 8: Commit** (only if Step 7 required any fixes)

```bash
git add -A
git commit -m "fix: address verification findings from premium-document pass"
```

---

## Self-Review Notes

- **Spec coverage:** Part A §1–11 → Tasks 3–4; Part B §1–7 → Tasks 7–10; Part C → Task 5; Part D → Task 12. Backend schema/settings → Task 1. Shared QR → Task 2. The medical-safety instruction ("must be reviewed... do not hard-code") → Task 6's reviewed-gate, called out again in the Global Constraints.
- **Step scan:** steps that said "handle the rest the same way" point at a concrete existing function/element to mirror (`cellNotes`, `vitalsBox`'s conditional push, `lab_result_ready_for_doctor`'s dedupe) rather than leaving it open-ended.
- **Type consistency:** `instructions` (catalogue-sourced) vs. existing `notes` (doctor free text) on `PrescriptionPrintItem` is called out explicitly in Task 3 to avoid the two being conflated by a later task.
- **Review Focus:** the five entries above each have an owning task's test (Task 4, Task 5, Task 9 ×2, Task 3).
- **Proportion:** no task step carries a full function body beyond the one algorithm (delta-percent formula, Task 7) and one safety-critical gate (reviewed-interpretation filter, Task 6) that the spec itself pins; everything else points at an existing file/pattern to mirror.
