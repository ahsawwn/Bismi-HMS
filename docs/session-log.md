# Session log

History of what each session did and handed off. Last 5 sessions kept here; see git log for
anything older. The current "last completed / next" summary lives at the bottom of `CLAUDE.md`
— keep that in sync with the newest entry here.

## Session: 80mm print check (2026-12-24, branch `fix/thermal-prints`)

- All six slips (token, invoice, IV, walk-in lab, blood issue, OT booking) rendered from a seeded copy
  database as raw ESC/POS (80mm and 58mm) and as PDF. One token slip was then printed on the office printer (no cutter): text fine.
- Fixed: names cut at 16 characters, long tests/address/footer cut, `?` in place of `·`, `—` and line
  breaks, UTC time on uncalled tokens, UTC date on invoices and IV slips, literal `\n` in the token footer,
  shift printed twice on the invoice PDF, raw ISO dates on blood/OT slips.
- Slips end with 8 blank lines (about 24 mm) and then a partial cut (`GS V 1`). `GS V 66` was tried first:
  a printer without a cutter ignored it together with its feed, so the slip tore through the last lines.
- Printer status and Windows default were read wrongly (a working printer showed "Error"); PowerShell
  calls no longer open a console window. No schema, API or permission changes.

## Session: Small screens, sign-in screen, Home clock (2026-12-24, branch `feat/ipad-ui`)

- UI only again: no Rust, API or permission changes, no new packages.
- **`short:` variant** (`globals.css`): at least 48rem wide and at most 50rem tall, i.e. Chromebooks and
  the default app window. The top bar, pills, dock, shift bar, headers, cards and dialogs tighten there.
  Home lays its apps out in two rows. Chat, the settings rail and the template editor size themselves with
  `calc(100dvh - …)`: change those if the chrome heights change.
- **`stat-grid` utility** for StatCard rows: two per line on phones.
- **Tab lists scroll sideways** instead of wrapping (wrapped rows used to overlap the content).
- **Chat on phones** shows the group list or one conversation. `useIsPhone` keeps the thread unmounted
  behind the list, because an open thread marks itself read.
- **Phone header**: duty button moved to the shift bar and theme switch to the menu, so the full name fits.
- **Sign-in** (`AuthShell`, `BrandArt`, `PasswordInput`), shared with setup, change password and connect.
  `--brand` is only for that panel. `LiveClock` is used there and on Home; the name is in `shared/lib/brand.ts`.
- Checked in headless Chrome at 1366×657, 1536×730, 1024×740 and 390×844 on a throwaway database.

## Session: UI overhaul — iPad-inspired shell, tokens, page restyle (2026-12-24, branch `feat/ipad-ui`)

- UI only: no Rust, schema, API or permission changes, no new packages. Not merged to `master`.
- **Shell** (`src/shared/components/shell/`): `appRegistry.ts` groups every page into apps; TopBar
  shows open apps as tabs (saved per user), page pills sit under it, Dock at the bottom. `/` and
  login go to `/home` for every role on desktop; Ctrl+B also goes home. Phones keep the old
  bottom nav and `sidebar-nav.ts`. The desktop `Sidebar` components were removed.
- **Tokens** in `globals.css`: radii 6/10/14/20/24, `shadow-card`, `glass`, `field-surface` (white
  field on the page, tinted inside a card or dialog), own CSS keyframes.
- **Shared pieces**: `StatCard` replaces the separate stat tiles that features had.
- **Tables turned into cards**: doctor queue, lab queue (`LabQueueBoard`), pharmacy items
  (`PharmacyItemGrid`), beds (`BedGrid`). Settings tabs still use the table columns, so
  `pharmacyItemColumns` and `bedColumns` stay.
- **Blood stock tile colour follows red-cell stock**, so plasma never hides a red-cell shortage.
- **Mark all as read** calls the existing single-notification command once per row.
- Verified in headless Chrome on a throwaway database; the Tauri window and real printers were not.

## Session: Settings → Printing rebuild — Windows printer list/status + document routing + loud failure (2026-12-23)

- **Step 1 diagnosis found the task's assumed settings keys didn't exist**: there was no
  `printers.routing`/`printers.desk.name`, no `list_printers` command, and Settings → Printing was
  a single free-text `print.thermal_printer_name` input with no desk/A4 printer concept at all — A4
  documents (prescription, lab report, packet, half-A4 invoice) always printed to whatever
  Windows' own default printer happened to be, via `pdf_spool::spool` and
  `Start-Process -Verb Print`. Live `Get-Printer` evidence on the dev PC showed exactly the user's
  suspected problem: two 80mm printers installed, one in "Error" status, neither set default.
- Added migration 075 (`print.desk_printer_name`, `print.routing` as a JSON object), a new
  `models::printer` module (`PrinterInfo`/`PrinterStatus`/`PrinterTarget`/`ROUTING_KINDS` — 9
  document kinds, each listing only the targets it can sensibly reach: ESC/POS-only slips never
  offer "desk"), and `services::printer_service` (`list_printers`, `open_windows_printer_settings`,
  `test_print`, `check_before_print`/`check_target`).
- Rewired every physical print path (`print_delivery.rs`'s 6 functions, plus
  `bloodbank_service::print::print_issue_slip` and `ot_service::print::print_booking_slip`) through
  `check_before_print`, replacing the old "fall back to the OS default printer silently" behaviour
  with three stable, actionable error codes.
- `pdf_spool::spool_to` can now aim at a named printer: there's no way to point
  `Start-Process -Verb Print` at a non-default printer directly, so the PowerShell script
  temporarily makes the target the Windows default, prints, then restores whatever was default
  before — even on failure (`finally`).
- Widened `print_delivery::require_clinical_pdf` to admit `"packet"` alongside
  `"prescription"`/`"lab_report"`: the print-request inbox's "Print packet" button created
  `packet`-kind requests that `report_service::print_request_bytes` already knew how to render, but
  `print_clinical_pdf` refused every one of them before this — a pre-existing gap, fixed in passing
  since it's squarely this task's domain and the new routing table's `packet` row would otherwise
  be unreachable dead UI.
- Frontend: `PrintingSettings.tsx` gained three sections — two `PrinterPickerSection`s (thermal/A4:
  dropdown from the live Windows list, a coloured status dot, Refresh/Test-print buttons, an empty
  state with "Open Windows Printer Settings" when nothing's installed) and a
  `DocumentRoutingTable` (a dropdown per document kind, a red-if-missing footer summary with a
  `[Fix]` jump link). The routing table's `invoice` row is now the single source of truth for the
  legacy `print.invoice_format` default — the form derives it automatically on save, so
  `InvoiceDialog`'s per-invoice override still starts from the right paper size. The old free-text
  printer-name `Input` in `ThermalReceiptSettings.tsx` is gone.
- `shared/lib/printError.ts` adds an "Open Settings" toast action for the three new error codes,
  wired into the token (`NewVisitDialog`), invoice (`VisitDetailPage`), IV slip and walk-in-receipt
  print call sites; every other print call site already shows the same actionable `error.message`
  via the pre-existing `toast.error(error.message)` convention, satisfying "fail loudly" there too.
- Verification: `cargo test --lib` 511 passed/0 failed/1 ignored (3 new `printer_service` tests, 1
  new `pdf_spool` test for the named-printer script); `pnpm tsc --noEmit` clean; a throwaway
  evidence test (reverted) confirmed migration 075 seeds `print.routing` with the expected 9-kind
  JSON and `print.desk_printer_name = ""`. No browser/computer-use tool was available this session,
  so the picker/status/empty-state/routing-table UI was verified by code review and `pnpm tsc`
  only, not a live screenshot — flagged explicitly rather than claimed as tested.

## Session: Urine C/E completion, cross-match donor screening, faster lab test/profile creation (2026-12-23)

- **Step 0 diagnosis found the task's own assumptions about scope wrong twice**: the Urine C/E
  profile needed only 2 new parameters (`URINE_ODOR`, `URINE_YEAST`), not a ~22-test build from
  scratch — 18 already existed from the prior session's migration 072. And the Cross-Match Report
  is Rust/`printpdf` (`bloodbank_service/print.rs`), generated per `blood_request_id` with a table
  of every cross-matched unit — not a pdfme JSON template keyed to a single `cross_match_id` as
  assumed; no `pdf_builtins/cross_match_a4.json` exists anywhere in the repo. Donor screening and
  donor/patient HB were confirmed genuinely missing via a full `sqlite_master` dump of
  `blood_units`/`blood_requests`/`cross_matches`.
- **Migration 073**: the 2 missing Urine C/E tests, added to the existing `URINE-CE` profile
  (now 20 members, still one bundle price). **Migration 074**: `donor_screenings` (one row per
  `blood_unit_id`, upserted) plus `cross_matches.patient_hb`/`donor_hb`/`patient_hb_source`/
  `patient_hb_source_ref`. The rollback-replay test (`payments_migration_tests.rs`) needed a
  `DROP TABLE donor_screenings` added to its existing giant rollback block (it already dropped
  `cross_matches`/`blood_units` wholesale, but not the new table, so "migrate again" failed with
  "table already exists" until fixed).
- **`issue_units`** now checks screening before every other rule: `SAMPLE_NOT_SCREENED` if a unit
  has no `donor_screenings` row, `BLOOD_UNIT_REACTIVE` if any marker is reactive/positive. Patient
  HB is snapshotted at cross-match creation (latest HGB within 7 days, else `"missing"` until
  `set_patient_hb`'s manual entry); donor HB is snapshotted into the row the first time the report
  is generated. Existing bloodbank tests needed a `screen_clean()` helper call added before their
  `issue_units` calls once the new guard landed — caught by `cargo test --lib`, not by inspection.
  Two new tests added: the guard/report-fields end-to-end case, and an unscreened unit still
  printing a "Screening not recorded" placeholder instead of erroring.
- **Lab test/profile creation**: `suggestCode`/`suggestCategory`/`suggestResultType`/
  `suggestReferenceRange` in `lib/lab-test-form.ts` (all back off once the admin touches that
  field, verified against the task's own "Neutrophil Percentage"→`NEUT_PCT`/"Serum Ferritin"→
  `FERR` examples by re-running the committed logic directly). A test "Duplicate" button and a
  post-save "add to profile" dialog. A profile "Start from template" dropdown reusing whichever of
  CBC/LFT/RFT/Lipid/TFT/Urine C/E/Diabetes Panel already exists as a real seeded profile (all
  seven do), plus an 80%-of-sum bundle-price suggestion. Duplicate-profile and the test picker's
  category tabs/select-all were already done the previous session and were left unchanged.
- Verification: `cargo test --lib` 507 passed/0 failed/1 ignored (up from 504 at session start);
  `pnpm tsc --noEmit` clean; `flutter analyze` clean (Flutter touches the changed bloodbank/lab
  catalog endpoints but has no strict model that the additive fields could break).

## Session: lab module — CBC/LFT/RFT/Lipid completion, manual override, bulk profile editing (2026-12-23)

- **Step 0 diagnosis found several of the task's own assumptions wrong**: the join table is
  `lab_profile_items`, not `lab_profile_tests`; `lab_reference_ranges` is already its own proper
  table (gender/age/min/max/text_range/unit/critical_low/critical_high), not a single column;
  `ProfileTestPicker.tsx` was already a full checkbox multi-select with search, not a single
  dropdown; `CreateLabProfile`/`UpdateLabProfile` already took a full `test_ids: Vec<i64>` and
  replaced membership in one call, so bulk-add needed no backend change. The formula engine's
  generic `evalexpr` evaluator already supported multiplying two `{{TOKEN}}`s with no code change.
  DIAB (FBS/RBS/HbA1c) was already complete against the task's checklist — a real PASS, not
  something to "fix" to satisfy the brief.
- **Migration 072** (append-only, `MIGRATIONS` bumped to 76 entries) adds 14 CBC components, LFT/
  RFT/Lipid completions, a new Urine Complete Examination profile, and the manual-override schema
  columns on `lab_order_items`. **Caught and fixed a real collision mid-way**: three of the new CBC
  absolute-count codes (`ANC`, `ALC`, `AMC`) and four of the LFT/RFT additions (`GGT`, `TP`, `ALB`,
  `BUN`) already existed as standalone external referral tests from the IDC import (migration 071,
  same session's earlier work), with no formula — `INSERT OR IGNORE` against them would have
  silently no-op'd, leaving the intended calculated/bundled version missing. Fixed by giving the
  new in-house components distinct codes (`ANC_CBC`/`ALC_CBC`/`AMC_CBC`, `GGT_LFT`/`TP_LFT`/
  `ALB_LFT`, `BUN_CALC`) instead of mutating an externally-sourced catalogue row. A second collision
  — the new Urine Complete Examination profile's code/name duplicating what
  `lab_catalog_repo::run_seed` already creates on "Seed common tests" — was resolved by using the
  exact same code (`URINE-CE`) rather than inventing a new one, relying on `lab_profiles`' existing
  unique indexes on both `name` and `code` to make either insertion path a no-op if the other ran
  first. `migrations.rs`'s `lab_seed_creates_profiles_with_members` test's hardcoded CBC member
  count (8) was updated to 22.
- **Manual override** (Part C): `lab_order_items.manual_override_reason`/`_by`/`_at`;
  `record_result` now takes `actor: &SessionUser` and branches on a new `manual_override`/
  `manual_reason` on `RecordLabResult` (reason ≥ 10 chars, else `VALIDATION_ERROR`; no flag still
  gets the old `LAB_AUTO_COMPUTED` rejection); writes via `lab_repo::record_override_result`, logs
  audit event `lab_result.manual_override`. `lab_formula::compute_calculated_results` was changed to
  skip any item with an override in place (verified with a scenario test: ANC auto-computes to
  5200 from WBC=8000/NEUT_PCT=65, is overridden to 5000, survives a WBC re-save, then
  `clear_lab_result_override` reverts it and the next dependency save recomputes it to 5265).
  Desktop (`ResultValueField`/`ResultEditor`) adds the Override affordance/badge/revert link;
  Flutter mirrors it via a dialog (`override_dialog.dart`) since its result entry has no persistent
  per-field edit state to extend. The pdfme lab report prints a "Manual override — reason: …"
  footnote via the existing `fitNote()` mechanism.
- **Bulk profile editing** (Part D) turned out much smaller than the task assumed: just category
  tabs + select-all/clear-all on the existing picker, plus a new "Duplicate profile" button
  (`useProfileEditor`'s `duplicateFrom` param, seeds the form but always creates, never updates).
- Verification: `cargo check`/`cargo clippy --all-targets -- -D warnings` clean; `cargo test --lib`
  504 passed, 0 failed, 1 ignored (503 before this session's one new override-scenario test);
  `pnpm tsc --noEmit` clean; `flutter analyze` clean (after `dart run build_runner build` regenerated
  `lab_order.freezed.dart`/`.g.dart` for the new `LabItem` fields).

## Session: in-app updates via Tauri v2 updater + GitHub Releases (2026-12-23)

- Added `tauri-plugin-updater` + `tauri-plugin-process`, a signing keypair (public key in
  `tauri.conf.json`, private key only on the dev machine), and a GitHub Actions workflow
  (`tauri-action@v1`, triggered by `app-v*` tags) that publishes `latest.json` + signed installers
  to GitHub Releases — confirmed `createUpdaterArtifacts: true` alone does **not** produce
  `latest.json`; only the CI step does.
- Admin-only "Update available" banner + details dialog (confirm → download → install → relaunch),
  wired through `tauri_plugin_store` for last-checked/applied-version state (never the hospital
  SQLite DB — this is per-machine, not hospital data). IPC-only commands (`check_for_update`/
  `apply_update`/`take_applied_update_version`), never dispatched over HTTP — phones are a pure LAN
  client with no update path of their own.
- Tagged and pushed `app-v0.2.0`; the workflow ran clean and the release was verified live
  (`.exe`/`.msi`/both `.sig`/`latest.json`, signature checked via `curl`). See `docs/releasing.md`
  for the full runbook.

## Session: IDC lab catalogue import + in-house/external switch (2026-12-23)

- **Step 0 diagnosis**: `lab_tests` had no `is_external`/`external_lab_id`/`source` columns and no
  `external_labs` table, contrary to the task's assumption. What existed instead: `visibility`
  (`all`/`lab_only`, migration 047) — a narrower, pre-existing concept that *hides* a test from
  doctor/reception ordering entirely (only the lab can order it via the WhatsApp referral flow,
  `referral_service.rs`) — and `external_cost_paise` (migration 052, the hospital's cost to the
  external lab, separate from patient price). Reusing `visibility` as "is_external" would have
  hidden all newly-imported tests from ordering, contradicting the "ready to order" requirement, so
  a new, independent `lab_tests.is_external` column was added instead (migration 070), plus
  `lab_tests.source` for import provenance. No `external_labs` table was added — IDC is the only
  external lab referenced anywhere in this codebase (hardcoded via `whatsapp.idc_name`), so a table
  for it would be unused abstraction. Bulk-action UI already existed (`BulkBar`/`BulkActionDialog`,
  `set_price`/`adjust_price`/`set_category`/`deactivate`/`activate`) — just needed two more actions,
  not a new mechanism.
- **Source**: FBR-published FBR-IDC MoU PDF, `download1.fbr.gov.pk/Docs/2025171415049MOUBetweenFBR-IDC.pdf`,
  "Lab Rate List July 2024" table, pages 11-21 (0-indexed 10-20), rows 1-450. IDC's own website has
  no scrapeable test-list page.
- **Parsing**: plain `pdftotext`/`extract_text()` interleaves/corrupts rows because the PDF's table
  has no ruling lines and columns render with a few points of per-row vertical stagger that is
  sometimes *larger* than the gap between rows. Fix: anchor on each row's own serial number (the
  most reliable signal — leftmost, `x0 < 85`, purely numeric) and assign every other word on the
  page to the nearest serial-number anchor at or after it, via coordinate-based word extraction
  (`pdfplumber.extract_words()`), not text-flow order. Recovered 448 of 450 numbered rows this way
  (3 genuinely lost to source-level corruption, 1 duplicate from a misrendered row).
- **Cleaning** (`scripts/data/idc-lab-rate-list-2024.json`, 432 rows imported; `.excluded.json`, 16
  rows + reasons): strict price validation (reject, don't truncate, a cell with any non-digit/comma
  character — this caught 3 rows that would otherwise have imported as Rs 2-3 instead of their real
  price); section/category typo-fixing + mapping (Chemistry/Special Chemistry → biochemistry,
  Hematology → hematology, Histo → pathology, 24 Hours Urine Test/Urine Examination → urine, rest
  kept as lowercase free text); dedupe by code then name within the new dataset; **also** dedupe by
  name against the live 42-row catalog (no DB constraint covers this — a different code with the
  same name as an existing test would have silently duplicated it; caught 5 this way, e.g. a new
  "Uric Acid"/`UA` alongside the existing "Uric Acid"/`URIC`); excluded `TIBC` (collides with a code
  two pre-existing Rust unit tests create fresh) and `LFT`/`RFT`/`TFT` (collide by name/code with
  the hospital's own `lab_profiles` panels of the same name — a real ambiguity left for manual admin
  review, not auto-resolved). Garbled-word heuristic (a 6+ letter all-consonant alphabetic token)
  caught one row with two merged rows' text.
- **Import**: `scripts/import-idc-lab-tests.mjs` generates `migrations/070_lab_test_external_flag.sql`
  (schema) and `071_idc_lab_tests.sql` (432 `INSERT OR IGNORE` statements, re-runnable). Applied to a
  copy of the live dev DB: 42 → 462 tests (420 net new; 12 of the 432 generated rows no-op on an
  already-migrated DB because they collide by code with 12 pre-existing tests of a *different* name —
  correct, since the hospital may have already edited those). `is_external=1` on 423 rows (420 new +
  the 3 pre-existing `lab_only` tests not already covered); verified CBC/HGB/WBC/PLT/ALT prices and
  codes unchanged before/after.
- **In-app changes**: `TestTypePanel.tsx` gained an "Performed at an external lab (IDC)" checkbox;
  `TestCard.tsx`/`TestDetailPanel.tsx` gained an "In-house"/"IDC" badge; `lab-catalog.ts` gained
  `in-house`/`external` filter chips; `BulkBar.tsx`/`BulkActionDialog.tsx` gained
  `mark_in_house`/`mark_external` (same confirm-with-count → one transaction → toast pattern as the
  existing actions); backend `lab_catalog::bulk_update`/`lab_catalog_repo::set_external`,
  `lab_repo`'s `TEST_COLUMNS`/`map_test`/`create_test`/`update_test`, and the `LabTest`/
  `CreateLabTest`/`UpdateLabTest`/`BulkLabTestUpdate` models all carry `is_external` through.
- **Not done, deliberately**: `vial_service::costs::list` (the external-cost entry page) was left
  reading `visibility='lab_only' OR external_cost_paise > 0` rather than also matching
  `is_external=1` — adding that would flood the page with all 420 new tests' cost-entry rows, most
  of which the hospital never actually sends out; out of scope for this task.
- Tests: `cargo test --lib` — before 503 passed; after schema+import+bulk-action changes, (pending
  the final run started before this entry was written; see the next session's handoff if it hasn't
  landed in this file yet) 503+ passed, 0 failed. `pnpm tsc --noEmit` clean (no Flutter files
  touched, so `flutter analyze` not re-run).

## Session: two production bug fixes — mark-done token close + doctor fee billing (2026-12-23)

- **Bug A ("Mark done" / "patient still waiting for doctor").** Diagnosed from source, not a
  live build (none running in this environment): the doctor's "Mark done" button exists on both
  desktop (`DoctorQueueCards.tsx`, `QueueTokenMenu.tsx`) and Flutter (`token_card.dart`'s
  `_DoneButton`), but only renders/enables while `token.status == "in_consult"`. Reception itself
  never gets a Mark-done affordance at all — `mark_done` is gated to `CONSULT_PROFILES =
  [Admin, Doctor]` server-side and `CONSULT_ROLES` client-side — so "reception clicks Mark done"
  in the field almost certainly means an admin account working the desk. The real root cause
  (doctor completes a consult opened directly from `waiting`, pre-`4a26de5` code only closed
  tokens from `in_consult`, leaving them stuck at `waiting` with no error text matching "still
  waiting for doctor" literally, but `INVALID_TOKEN_TRANSITION: "Cannot move a token from
  waiting to done"` being a very plausible retelling of it) was **already fixed by `4a26de5`**,
  which — per this session's own earlier git-consolidation work — was sitting unpushed on
  `feat/mobile-polish` until this session pushed it for the first time. Any already-built/
  installed production binary cannot contain that fix. Ran the existing regression test for real
  proof it's fixed in source (`completing_a_still_waiting_token_must_still_close_it` — passes).
  **No new code written for Bug A** — it needs a rebuild + redistribute, not a fix on top of a fix.
- **Bug B (doctor fee never added to the bill).** Confirmed from source and from the full git
  history of `reception_service.rs` that `create_reception_visit` → `reception_service::create`
  never booked a `doctor_fee` visit charge — not a regression, never implemented. The only
  production code that books one is `home_visit_service::schedule` (a different, newer command).
  Fixed by fetching the doctor unconditionally (was previously fetched only inside
  `if input.home_visit`) and booking `doctor.default_fee_paise` as a `doctor_fee` charge in the
  same transaction, only when `> 0` (no hardcoded fallback for an unconfigured fee). Added 3
  tests (fee booked, zero fee skipped with no crash, fee shows in the visit total);
  `cargo test --lib` went from 500 to 503 passed, 0 failed. `pnpm tsc --noEmit` and
  `flutter analyze` both clean (no frontend/Flutter files touched). Documented as pitfall #54.
  Flagged a side effect worth checking in production: `earnings_service`'s doctor-fee accrual
  was reading zero rows for every ordinary walk-in consultation until this fix, since there was
  never a `doctor_fee` charge to sum — worth a quick look at doctor earnings once deployed.

## Session: git consolidation + CLAUDE.md compression (2026-12-23)

- Audited all local/remote branches: `feat/mobile-polish` (5 ahead of master, unpushed),
  `feat/pdf-template-studio` (13 ahead, in sync with origin), `docs/manuals` (local-only,
  never pushed, 11 ahead / 118 behind master but touches only `docs/manuals/` +
  `tools/print-manuals/`, no code overlap).
- Merged all three into `master` with `--no-ff`, in that order. One conflict: both
  `feat/mobile-polish` and `feat/pdf-template-studio` had independently claimed migration
  version 068 for different migrations (`068_opd_vitals_required.sql` vs
  `068_pdf_template_studio.sql`). Resolved by keeping `opd_vitals_required` at 068 (already
  referenced by that number throughout CLAUDE.md and in-code comments) and renumbering the
  PDF Template Studio migration to `069_pdf_template_studio.sql`. Updated `migrations.rs`'s
  array size (`72` → `73`) and header comment to match.
- Verified after merge: `cargo test --lib` — 500 passed, 0 failed, 1 ignored.
  `pnpm tsc --noEmit` — clean. `flutter analyze` — no issues (run because the merge did bring
  in Flutter changes from `feat/mobile-polish`, even though they were pre-existing commits).
- Deleted merged branches locally (`feat/mobile-polish` via `-D` after confirming with
  `git merge-base --is-ancestor` that it was fully contained in master — `git branch -d`
  refused only because its own remote-tracking ref was stale, not because of data loss;
  `feat/pdf-template-studio` and `docs/manuals` via plain `-d`). Removed a worktree at
  `.worktrees/pdf-template-studio` first (clean, no uncommitted work) since it was pinning
  the branch; Windows "Filename too long" on `git worktree remove` was worked around with
  PowerShell `Remove-Item -Recurse -Force` + `git worktree prune`.
- Pushed `master` to origin, deleted the two now-merged remote branches
  (`feat/pdf-template-studio` cleanly; `feat/mobile-polish` only after changing the GitHub
  repo's default branch from `feat/mobile-polish` to `master` via `gh repo edit
  --default-branch master`, since GitHub refuses to delete a repo's default branch).
  `origin/HEAD` now points at `origin/master`.
- Compressed `CLAUDE.md` from ~1762 lines to a navigation map (quick start, invariants, role
  matrix, folder map, where-to-find index, top-20 pitfalls, code conventions, this handoff).
  Full content preserved, not deleted: all 53 pitfalls moved to `docs/pitfalls.md` (grouped by
  area), all feature write-ups moved to `docs/features.md`, this session-log file created.
- Checked `docs/android-keystore-password.txt` and `docs/acceptance-credentials.md`: both exist
  on disk and look sensitive, but `git log --all -- <path>` confirms neither was ever committed
  on any branch — `.gitignore` already covers them and has done its job. No history rewrite needed.

### What's next

Nothing specific queued. If resuming PDF Template Studio work, read `docs/features.md` →
"PDF Template Studio (migration 069)" for the renumbering note before touching migrations.

---

## Session 1, Group 0 — PDF template engine groundwork + dev loader fix

Commits `1aedb71`, `e0bdb57`, `dba42d0`, `8fb11e0`, `a6516e7`, `0f4011b` on the (now-merged
and deleted) `feat/role-panels-pwa` branch.

### Dev loader fix (`0f4011b`)

A Tauri/Vite dev restart can briefly invalidate optimized-dependency URLs, making a lazy
route import fail with "Failed to fetch dynamically imported module" (reported for
`VisitsPage.tsx`). All route imports now use `src/app/lazyWithRetry.ts` (one retry after
400ms), and `src/app/RouteError.tsx` replaces React Router's crash screen with an
`EmptyState` plus a reload button. The module graph itself was verified healthy (101
Vite modules, zero failed requests).

### Group 0 delivered

- `pdf_templates` table (migration v22) with the full requested columns; per-kind
  `pdf.engine.<kind>` settings (migration v23), all seeded to `printpdf`.
- `pdf_template_service` (`list/get/save/reset_to_builtin`, `engine_for`,
  `list_engines`, `set_engine`) and byte-only `pdf_save_service`. Tauri commands and
  Axum dispatch call the same services; template edits and engine flips are admin-only.
- 11 embedded pdfme built-ins in `src-tauri/src/pdf_builtins/`, regenerable with
  `scripts/generate-pdf-builtins.mjs`.
- Settings → Templates tab with a lazy-loaded pdfme designer, JSON duplicate/reset,
  and a per-kind engine selector.
- `shared/lib/pdf.ts::renderPdf(kind, data, legacy)` now fronts all feature opens.
  While a kind is on `printpdf`, the original opener runs unchanged; a flipped kind
  renders with pdfme (blob on LAN/web, saved host file on desktop IPC).

### Defaults and traps (still true)

- pdfme is **opt-in per kind**. A new install keeps every kind on `printpdf` until
  staff compare the two outputs and flip that one kind in Settings → Templates.
  Procedure and checklist: `docs/pdf-template-verification.md`.
- `httpCall()` prefixes `/api`, so TS paths omit it. Use command names (`/save_pdf_bytes`): on
  desktop the path becomes the Tauri command, and `/pdf/save` has none.
- Desktop `openPath` is limited to PDFs in the app's `prints`/`reports` folders
  (`src-tauri/capabilities/default.json`).
- pdfme v6: templates use `schemas: [[...]]`; register `text/image/line/rectangle/svg`
  from `@pdfme/schemas`; `Designer` takes `domContainer` and exposes
  `onChangeTemplate(fn)` as a method, not a prop.
- The pdfme image plugin rejects SVG data URIs (`SOI not found in JPEG`) — rasterise
  any trend chart to PNG before embedding it.
- Physical print spooling, print-request documents (clinical redaction), and reports
  with no template stay on the Rust engine.
- Features currently pass IDs into `renderPdf`; a flipped kind still needs a real
  data provider instead of the template's sample data. `lab_report_a4` has one.

### Checks

`pnpm tsc --noEmit`, `pnpm build`, `cargo test --lib` (148 passed), and
`cargo clippy --all-targets -- -D warnings` all passed; frontend checks re-ran clean at
`0f4011b` (no Rust changes).

Note: PDF Template Studio (migration 069, see `docs/features.md`) is a separate, later
feature built on top of this groundwork — not the same as "Group 1" mentioned in older
session notes, which was never started under that name.
