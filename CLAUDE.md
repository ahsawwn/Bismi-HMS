# CLAUDE.md — Bismi Complex Hospital

This file is a navigation map, not an encyclopedia. It's loaded by every session, so keep it
short: invariants, role matrix, folder map, an index of where things live, and the top pitfalls.
Full feature write-ups, the complete pitfall list, and session history are in `docs/` — follow
the links at the bottom when you're actually working on that area.

## What this is

A desktop hospital-management app for Bismi Complex Hospital (Pakistan). It covers the
front desk (patients, visits, token queue), clinical work (doctor desk, consultations,
prescriptions, IPD wards/beds), the lab, pharmacy stock, and finance (invoices, income,
expenses, payroll, daily day-book, reports). Staff phones use a separate Flutter app
(`flutter-app/`) talking to the same backend.

It is one Tauri v2 app with an embedded Axum server on `0.0.0.0:3777`, so other machines
on the LAN (phones, reception PCs) can use the same React SPA over HTTP. Data lives in
SQLite at `%APPDATA%/bismi-complex-hospital/bismi.db`.

## Quick start

```bash
pnpm install
pnpm tauri dev                     # desktop app + embedded LAN server
pnpm tsc --noEmit                  # type-check the frontend
(cd src-tauri && cargo check)      # type-check the backend
cd src-tauri && cargo test --lib   # Rust unit tests
pnpm build                         # tsc + vite build into dist/ (embedded in the binary for Axum)
cd flutter-app && flutter analyze  # Flutter static checks (only if flutter-app/ changed)
```

The first run shows `SetupPage`, which creates the admin account. After that, `LoginPage`.

## Architecture

```
React SPA ──apiCall()──┬─ Tauri IPC  → commands/*.rs ─┐
 (src/shared/lib/api)  └─ HTTP /api  → server/*.rs  ──┴→ services/*.rs → db/ (repositories, SQL)
```

- Tauri commands and Axum handlers are thin; both call the **same** service function.
- Services hold the business rules. Repositories in `src-tauri/src/db/` hold the SQL.
- Migrations live in `src-tauri/src/db/migrations.rs`. Their order is authoritative.
- PDFs are built in Rust (`printpdf`) by default; pdfme templates are opt-in per kind.
- Axum serves the SPA via `include_dir` (`server/spa.rs`) — a `pnpm build` embeds `dist/`
  into the binary, so an installed exe needs no `dist/` on disk.
- Full system design (transport abstraction, shift lifecycle, QR attendance flow,
  permissions diagram, command matrix): `docs/architecture.md`.

## Invariants (must not break)

- Shift gate: no shift open ⇒ only `OpenShiftGate` renders for cash-handling roles.
- Day book math: `opening + income − expense − payroll == closing`.
- Invoice numbering (`{prefix}-{YYYYMMDD}-{seq}`) is issued once, at visit completion, never re-issued.
- Auth + session + role matrix (bearer tokens, 12h expiry).
- `command → service → repository` — no SQL in commands, no logic in Axum handlers.
- Tauri commands and Axum handlers call the **same** service functions.
- Zod at the API layer — every response parsed. TanStack Query in hooks — no `useEffect` fetching.
- shadcn primitives only. Money in integer paise, formatted only via `formatMoney` — no inline `₹`/`Rs.` strings.
- PDFs generated in Rust (`printpdf`) by default; pdfme opt-in per kind after side-by-side verification.
- Feature-first folders (`src/features/<domain>/{components,hooks,api,schemas}`).
- One SPA, responsive, role-gated — no `/m/*` fork. The Flutter app is a separate codebase;
  never fork the SPA or add phone-only routes to it instead.
- Patient picker: `shared/components/ui/patient-picker.tsx` — no inline pickers.
- Deletes are admin-only; reception may create/edit its own desk records but never delete.
- Never call `invoke()` directly from a component — always through `shared/lib/api.ts`.
- Money/stock writes never leak to doctor or lab DTOs/screens (see pitfalls #1).
- Permissions are additive (role AND permission) — never replace a role check with a permission check.

## Role matrix (8 roles)

Canonical roles: `src-tauri/src/auth.rs`. Frontend mirror (route gating only): `src/features/auth/lib/roles.ts`.

On desktop every role lands on `/home`; the table lists each role's main page and phone landing.

| Role | Sees / can do | Main page |
| --- | --- | --- |
| admin | Everything: settings, users, audit, backup, shift oversight, all deletions/corrections; browses without a shift. Phone: read-only | `/` · phone `/admin/today` |
| reception | Front desk (queue, visits, patients), open/close shift, attendance QR station, lab ordering, IPD admit, trolley, finance reads. No deletes. Phone: lookup, register patients, create visits | `/queue` · phone `/reception/today` |
| doctor | Clinical only: queue, consults, prescriptions, lab orders, IPD read. **No money.** | `/doctor/queue` |
| lab | Lab orders/results/refusals, test catalog, lab-led intake. **No money.** | `/labs` |
| pharmacy | Pharmacy items, stock movements, low-stock, trolley, own shift | `/pharmacy` |
| accountant | Dashboard, invoices, income, expenses, payroll, daily records, reports, own shift | `/dashboard` |
| nurse | Phone only, own ward: beds, vitals, IV, notes, call staff, tasks. **No money.** | phone `/nurse/beds` |
| cleaner | Phone only: tasks (accept/start/complete), notifications, profile. **No clinical data, no money.** | phone `/cleaner/tasks` |

Backend role-group constants: `ADMIN_ONLY`, `DESK_ROLES`, `FINANCE_ROLES`, `CLINICAL_READ_ROLES`,
`PRESCRIBER_ROLES`, `LAB_ROLES`, `LAB_READ_ROLES`, `PHARMACY_ROLES`, `TROLLEY_ROLES`, `SHIFT_ROLES`,
`QUEUE_ROLES`, `CONSULT_ROLES`, `NURSING_ROLES`, `NURSING_READ_ROLES`, `CALL_ROLES`, `BLOODBANK_ROLES`,
the `OT_*_ROLES`, the `GYNEC_*_ROLES`, `TASK_CREATE_ROLES`, `DOCUMENT_ROLES`, `ALL_ROLES`. Some commands
also need a permission on top (`auth/permissions.rs`). Full per-command table: `docs/architecture.md`.

## Folder map

```
src/
  app/                 App, providers, router, layouts (MainLayout = shift gate)
  features/<domain>/   components/ hooks/ api/ schemas/ (+ lib/ where needed)
  shared/
    components/ui/     shadcn primitives + money-input, patient-picker, status-badge
    components/data-table/ DataTable + toolbar/pagination/filters
    lib/               api.ts, http.ts, tauri.ts, session.ts, utils.ts
  styles/globals.css   theme tokens, utilities
src-tauri/src/
  auth.rs              Role enum + role constants + require_any / require_authenticated
  commands/            Tauri commands (thin)
  server/              Axum router + handlers (thin)
  services/            business logic, one file per domain
  db/                  connection, migrations, repositories
  models/              serde structs shared by commands/handlers
  reports/pdf.rs       printpdf builders
flutter-app/lib/
  features/<domain>/   same feature-first pattern as the SPA
  app/                 router, providers, shell_routes.dart (role → bottom nav)
docs/architecture.md   detailed rules + full role/command matrix
docs/features.md       detailed per-feature rules (read when working on that feature)
docs/pitfalls.md       full pitfall list (this file has only the top 20)
```

## Where to find …

| Thing | Path |
| --- | --- |
| `formatMoney`, `formatMonth`, `cn` | `src/shared/lib/utils.ts` |
| Patient picker | `src/shared/components/ui/patient-picker.tsx` |
| Patient registration (search, create, conflicts) | `src/features/patients/components/registration/`, `hooks/usePatientRegistration.ts` |
| Patient rules (conflicts, edit audit, import, history) | `src-tauri/src/services/patient_service/` |
| Money input | `src/shared/components/ui/money-input.tsx` |
| Dialog layout, sizes, dirty guard | `shared/components/ui/dialog.tsx`, `ui/form.tsx`, `shared/hooks/useDirtyGuard.tsx` |
| DataTable | `src/shared/components/data-table/DataTable.tsx` |
| PageContainer (max width) | `src/shared/components/layout/PageContainer.tsx` |
| API bridge (`apiCall`, `apiDownload`) | `src/shared/lib/api.ts` |
| PDF builders (Rust) | `src-tauri/src/reports/pdf.rs` |
| PDF templates / engine / Template Studio | `src-tauri/src/services/pdf_template_service.rs`; UI `src/features/settings/TemplateStudioListPage.tsx`, `PdfTemplateEditorPage.tsx` |
| PDF renderer entry point | `src/shared/lib/pdf.ts` (`renderPdf`) |
| Lab report template + layout | `src-tauri/src/pdf_builtins/lab_report_a4.json`, `src/shared/lib/labReport/` |
| Lab report print dispatcher | `src/shared/lib/labReport/print.ts` |
| Lab report prior results | `services/lab_history.rs`; SPA `labs/api/labHistoryApi.ts` |
| Auth guard (backend) | `src-tauri/src/auth.rs` → `require_any`, `require_authenticated` |
| Auth guard (frontend) | `src/features/auth/components/RequireAuth.tsx`, `RoleGate.tsx` |
| Route → roles | `src/features/auth/lib/roles.ts` → `rolesForPath` |
| App registry (home grid, dock, tabs, page pills) | `src/shared/components/shell/appRegistry.ts` |
| Phone navigation groups | `src/app/layouts/sidebar-nav.ts` |
| Home screen | `src/features/home/` |
| Hospital name in the app chrome, live clock | `src/shared/lib/brand.ts`, `src/shared/components/layout/LiveClock.tsx` |
| Headline figure card | `src/shared/components/layout/StatCard.tsx` |
| Shift gate, paused banner | `src/app/layouts/MainLayout.tsx`, `features/shifts/components/PausedShiftBanner.tsx` |
| Shift open/pause/resume/close/gate | `src-tauri/src/services/shift_service.rs` + `shift_service/` |
| Shift state predicate, recovery | `services/shift_service/recovery.rs`, `recover.rs`; UI `features/shifts/components/recovery/` |
| Admin shift oversight (`/shifts`) | `services/shift_service/oversight.rs`; UI `src/features/shifts/ShiftsPage.tsx` |
| Payments ledger | `src-tauri/src/services/payment_service.rs`; SQL `db/repositories/payment_repo.rs` |
| Patient billing page, bulk/split collect, statement | `src/features/patient-billing/`; `src-tauri/src/services/patient_billing_service.rs` |
| IV pharmacy slip, IV catalog/pause/notes | `src-tauri/src/services/iv_service.rs`, `services/nursing_service/orders.rs`; UI `src/features/iv/` |
| Prescription A4 | `services/prescription_print.rs`; `src/shared/lib/prescription/` |
| Flutter doctor flow (queue, consult, prescription, labs, IV) | `flutter-app/lib/features/queue/`, `features/consult/` |
| Flutter lab flow | `flutter-app/lib/features/lab/` |
| Flutter notification center, ringer, listener | `flutter-app/lib/features/notifications/` |
| Flutter routes + bottom nav per role | `flutter-app/lib/app/shell_routes.dart` |
| OPD vitals (record, queue, mandatory gate) | `services/opd_vitals_service.rs`, `consultation_service.rs::assert_vitals_present_or_waived`; desktop `src/features/opd-vitals/`; Flutter `features/opd_vitals/` |
| Home visits | `src-tauri/src/services/home_visit_service.rs`; UI `src/features/home-visits/`; Flutter `features/home_visit/` |
| Nursing (ward scope, vitals, notes, IV status) | `src-tauri/src/services/nursing_service.rs`; desktop `src/features/nursing/`; Flutter `features/ward/` |
| Blood bank | `src-tauri/src/services/bloodbank_service.rs`; UI `src/features/bloodbank/`; Flutter `features/ward/blood_tab.dart` |
| OT (rooms, booking, checklist, sign) | `src-tauri/src/services/ot_service.rs`; UI `src/features/ot/`; Flutter `features/ward/surgery_tab.dart` |
| Gynec / OB | `src-tauri/src/services/gynec_service.rs`; UI `src/features/gynec/`; Flutter `features/gynec/` |
| Staff tasks | `src-tauri/src/services/task_service.rs`; UI `src/features/tasks/`; Flutter `features/tasks/` |
| Chat | `src-tauri/src/services/chat_service.rs`; UI `src/features/chat/`; Flutter `features/chat/` |
| Documents library | `src-tauri/src/services/document_service.rs`; SPA `src/features/documents/`; Flutter `features/documents/` |
| QR attendance | `services/qr_attendance_service.rs`; UI `src/features/attendance/components/qr/`; Flutter `features/attendance/` |
| Permissions layer | `src-tauri/src/services/permission_service.rs`, `src-tauri/src/auth/permissions.rs`; UI `src/features/permissions/` |
| Emergency trolley | `src-tauri/src/services/trolley_service.rs`; UI `src/features/pharmacy/trolley/` |
| Night pharmacy | `src-tauri/src/services/night_pharmacy_service.rs`; UI `src/features/pharmacy/night/` |
| Walk-in lab (receipt, reporting time) | `src-tauri/src/services/walkin_lab_service.rs`; UI `src/features/walkin-lab/` |
| Sample tubes + external lab | `src-tauri/src/services/vial_service.rs`; UI `src/features/vials/` |
| Earnings (doctor/staff shares) | `services/earnings_service.rs`; Flutter `features/earnings/` |
| Consult library, drug picker, name suggestions | `services/catalog_service/`; `src/features/catalog/` |
| Notification creation + delivery | `src-tauri/src/services/notification_worker.rs` (`enqueue_and_broadcast`) |
| Notification center / call staff | `services/notification_center_service.rs`; UI `src/features/notifications/components/` |
| SSE endpoint | `src-tauri/src/server/sse.rs`; broadcast channel `services/events.rs` |
| LAN override | Settings → Server & LAN; backend `services/lan_guard.rs` |
| Backup / restore | `services/backup_service.rs` |
| First-run seed + forced password change | `services/seed_service.rs`; UI `features/setup/` |
| System tray + auto-start | `src-tauri/src/desktop/`; SPA `src/features/desktop/` |
| Expense attribution | `expense_service/attribution.rs` |
| Referral tests (IDC) | `services/referral_service.rs`; Flutter `/lab/referral` |
| IDC lab catalogue import, in-house/external switch | `scripts/import-idc-lab-tests.mjs`; `lab_tests.is_external`/`source`; `docs/features.md` |
| Lab ordering grouped list | `src/features/labs/OrderLabTestsPage.tsx`; Flutter `features/lab_catalog/` |
| CBC/LFT/RFT/Lipid completion, manual override, profile picker/duplicate | migration `072_lab_profile_completion.sql`; `lab_service.rs::record_result`/`clear_result_override`; `features/labs/components/result-entry/`; `features/labs/components/profile-editor/`; `docs/features.md` |
| Urine C/E completion, donor screening, faster test/profile creation | migrations `073_urine_ce_remaining_tests.sql`/`074_donor_screening.sql`; `services/bloodbank_service/{crossmatch,print,screening}.rs`; `db/repositories/donor_screening_repo.rs`; `lib/lab-test-form.ts`, `lib/lab-profile-form.ts`; `docs/features.md` |
| Printer setup + document routing (Windows printer list/status/test print, `print.routing`) | migration `075_printer_routing.sql`; `services/printer_service.rs`, `services/print_delivery.rs`, `services/pdf_spool.rs::spool_to`; `models/printer.rs`; UI `src/features/settings/components/printer/`, `PrintingSettings.tsx`; `shared/lib/printError.ts`; `docs/features.md` |
| Theme tokens / utilities | `src/styles/globals.css` |

## Common pitfalls (top 20 — full list in `docs/pitfalls.md`)

1. **Never leak money to doctor/lab DTOs or screens.** Services must redact billing fields for these roles.
2. **Floats for money.** Always `paiseFromRupees` → `Math.round`; never store rupees.
3. **Adding a route without gating it.** Needs `rolesForPath`, an `appRegistry.ts` page (plus `sidebar-nav.ts` for phones), and a `require_any` in the service.
4. **Logic in a handler.** Axum handlers / Tauri commands only parse → call service → map result.
5. **Skipping Zod** on an `apiCall` response schema.
6. **Issuing invoice numbers early.** Assigned once, at visit completion, never on draft.
7. **Bypassing the shift gate.** No cash/stock mutation may run with no active session (`require_active_session`).
8. **New migrations out of order.** Always append; never edit a shipped migration.
13. **All notification creation goes through `enqueue_and_broadcast`.** Never insert into `notification_queue` directly.
15. **The Flutter app is a separate codebase, same Axum endpoints.** Don't fork the SPA or add phone-only backend routes.
17. **No `#[serde(alias = "snake_case")]` on HTTP inputs** — `dispatch::with_aliases` already sends both spellings.
23. **Patient conflicts (CNIC vs phone, different owners) are resolved by reception, never auto-merged.**
25. **Money/inventory writes require `require_active_session()`** — never post to someone else's shift.
28. **Blood compatibility matrix is a hard safety requirement** — any change needs `compat_tests.rs` passing.
33. **Frontend shift gate and backend `open_shift` must use the same state predicate** (`shift_service::state_of`).
36. **Permissions are additive (role AND permission)** — never swap a role check for a permission check.
41. **The Bismi seed refuses to run if any users/doctors/wards exist** (`SEED_REFUSED`).
47. **Lab result entry role check belongs at the service/dispatcher layer, not just hidden in the UI.**
49. **Critical capabilities (`consult`, `queue`, `prescriber`, `duty`) need typed "REMOVE" confirmation to remove from a role.**
50. **`vitals.opd_required` must seed `false`, never `true`** — don't gate day-1 doctors on untrained workflows.
53. **`save_consultation(complete: true)` must close the token from `waiting` or `in_consult`, not only `in_consult`.**
54. **`reception_service::create` must book the `doctor_fee` visit charge itself** (`doctor.default_fee_paise`, only when `> 0`, same transaction) — it never did; see `docs/pitfalls.md` #54.
55. **`lab_tests.is_external` is not `visibility`.** `is_external` is a badge/filter only, never hides a test from ordering; `visibility='lab_only'` hides it entirely (referral-only). Don't conflate them — see `docs/pitfalls.md` #55.
56. **A blood unit with no `donor_screenings` row, or any reactive marker, must never be issued.** `bloodbank_service::issue_units` checks this before every other rule (`SAMPLE_NOT_SCREENED`/`BLOOD_UNIT_REACTIVE`) — don't add an issue path that skips it.
57. **Every physical print path must call `printer_service::check_before_print` (or `check_target` for an explicit per-call override) before sending anything.** It is the only place that knows whether a document kind is disabled, unconfigured, or points at a printer Windows no longer has — skipping it silently drops jobs or prints to whatever Windows' current default happens to be.

## Code conventions

- **150-line file cap.** Split components/hooks before they pass it.
- **Money:** integer paise everywhere (DB, Rust, Zod, forms); display only via `formatMoney`; input only via `MoneyInput`/`ControlledMoneyInput`.
- **Errors:** Rust returns `AppError` with a stable `code`; frontend does `toast.error(error.message)` in `onError`; never swallow silently.
- **Data fetching:** `features/<d>/api/*.ts` → `apiCall(cmd, args, zodSchema)`; `hooks/*.ts` wraps it in `useQuery`/`useMutation`.
- **Forms:** react-hook-form + zodResolver; label above field, `gap-1.5`, error `text-sm text-destructive mt-1.5`.
- **UI:** shadcn primitives from `shared/components/ui`; `PageContainer`/`PageHeader`/`EmptyState`/`DataTable`/`Skeleton`.
- **Styling:** Tailwind v4 tokens, no hard-coded colours, CSS-only motion.
- **Shell:** The app uses an iPad-inspired shell: TopBar with tabs + Dock + Home screen. App registry at `src/shared/components/shell/appRegistry.ts` — add new apps there.
- **Tokens:** Design tokens in `src/styles/globals.css` — radius 20 for cards, 14 for inputs, 10 for buttons. Glass effects use the `.glass` class (top bar and dock only).
- **Animation:** No new packages for animation — CSS transitions only.
- **Commits:** conventional (`feat(scope):`, `fix(scope):`, `refactor(scope):`, `chore:`), one per milestone, on a feature branch.

## Session handoff

Last completed: **UI overhaul — iPad-inspired shell, design tokens, page restyle** (2026-12-24),
reviewed by the user, merged to `master` and released as v0.4.0. All phases
(tokens, shell, base components, pages D1–D5) are done; UI only, no Rust, schema or API changes.
- Desktop now opens on `/home` (app grid + summary); the sidebar is replaced by TopBar + Dock.
- Lab queue, pharmacy items and IPD beds are card boards instead of tables (search + filter, no
  column sort). Reports open their form in a dialog from a card grid.
- Small screens: use the `short:` variant (Chromebooks) and `stat-grid` (StatCard rows); sign-in is `AuthShell`.
- "Mark all as read" loops the existing per-notification call; there is no bulk endpoint.
See `docs/session-log.md`. Before that: Windows printer setup + document routing (migration 075),
urine C/E + donor screening (073/074), lab profile completion (072) — all in `docs/features.md`.

On branch `fix/thermal-prints` (not merged): all 80mm slips checked and fixed (`docs/pitfalls.md` #58);
still needs a real print at the hospital to confirm the automatic paper cut.

Next: update the reception PC to v0.4.0 after closing time, then check a real Chromebook, a real
phone and real printing.

## Detailed docs

- Architecture, transport, full command/role matrix: `docs/architecture.md`
- Full pitfall list (53+): `docs/pitfalls.md`
- Per-feature rules (blood bank, OT, gynec, tasks, chat, shifts, QR attendance, etc.): `docs/features.md`
- Session history: `docs/session-log.md`
- Mobile app setup, known device behaviour: `docs/mobile-setup.md`
- Mobile design system (Flutter tokens/components): `docs/mobile-design-system.md`
- PDF design system: `docs/pdf-design-system.md`
- PDF template engine verification procedure: `docs/pdf-template-verification.md`
- Handover notes: `docs/HANDOVER.md`
- LAN setup: `docs/lan-setup.md`
- Smoke test checklist: `docs/smoke-test.md`
- Android distribution: `docs/android-distribution.md`
