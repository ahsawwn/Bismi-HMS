# Session log

History of what each session did and handed off. Last 5 sessions kept here; see git log for
anything older. The current "last completed / next" summary lives at the bottom of `CLAUDE.md`
— keep that in sync with the newest entry here.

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
