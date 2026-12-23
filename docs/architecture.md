# Architecture

Bismi Complex Hospital is **one Tauri v2 binary with two front doors**: the desktop webview (`tauri://`) using Tauri IPC, and an embedded Axum server that binds `0.0.0.0:3777` by default (HTTPS when a certificate pair is installed) for LAN browsers and the waiting-room display. Both doors load the same built SPA from `dist/` and call the same Rust services; SQLite is the only source of truth. Money is integer paisa (1/100 PKR), displayed as `Rs 1,234.56`.

There are **no seeded users**. First launch shows administrator setup; later launches require username and password. Six built-in role definitions (`admin`, `reception`, `doctor`, `lab`, `pharmacy`, `accountant`) are seeded with fixed safety profiles; administrators can add more roles and edit their labels, order and capability sets. The backend enforces permissions on every command and every HTTP request, not just in the UI.

## Non-negotiable rules (1–50)

### Core and transport (1–18)

1. **Feature-first.** Business code lives in `src/features/<domain>/` with its own `components/`, `hooks/`, `api/`, and `schemas/`. Shared code in `src/shared/` stays domain-agnostic.
2. **One table implementation.** List pages only pass `columns`, `data`, and options to `src/shared/components/data-table/DataTable.tsx`. Never build another table.
3. **No raw `invoke()` in components.** Components call feature hooks; hooks call `<feature>/api/*.ts`; API modules call `apiCall()` in `src/shared/lib/api.ts`, which chooses Tauri IPC or HTTP. Binary PDF responses use its companion `apiDownload()` with the same token and expired-session handling.
4. **No SQL in commands, handlers, or services.** The Rust flow is `command/handler → service → repository → SQLite`. Raw SQL belongs only in `src-tauri/src/db/repositories/` and migration files.
5. **TanStack Query owns server state.** No `useEffect` fetching; mutations invalidate query keys.
6. **Zod is the source of truth.** Parse every response in the feature `api/` layer and derive types with `z.infer<>`.
7. **shadcn/ui primitives are the only button/input/dialog/table layer.** Business components compose primitives from `src/shared/components/ui/`.
8. **Strict TypeScript, no `any`, no `@ts-ignore`.**
9. **Money is integer paisa on both sides.** Call `formatMoney(paise)` only at display time; never store float rupees.
10. **One binary, two front doors.** Desktop and HTTP are transports over the same services, never separate implementations.
11. **Tauri front door.** `invokeCommand<T>()` wraps `@tauri-apps/api/core`; the persisted token lives in `tauri-plugin-store` and is restored into Rust session state via `restore_session`.
12. **HTTP front door.** `server::spawn` reads `server.enabled` (default `true`) and `server.port` (default `3777`; invalid or `0` falls back to `3777`) at startup, then binds Axum to `0.0.0.0:{port}`. If `tls/cert.pem` and `tls/key.pem` exist beside the database (or in `BCH_TLS_DIR`), it serves HTTPS with rustls instead; otherwise it falls back to plain HTTP. A busy port is logged but never blocks the desktop window.
13. **Same SPA.** The webview loads `dist/` through Tauri; Axum serves a copy embedded at compile time (`server/spa.rs`, `include_dir`, staged by `build.rs` without `dist/android` and `dist/desktop`). Unknown non-API paths fall back to `index.html`, so React Router handles `/login`, `/queue-display`, and deep links on both doors.
14. **Thin adapters.** Tauri commands and Axum handlers/dispatcher parse arguments and call services. Validation of business rules, permissions, and transactions stays in `services/`, written once.
15. **One capability matrix, enforced at both doors.** `src-tauri/src/auth.rs` is canonical. Unknown HTTP command names are rejected by `capabilities_for()` → 404; they never default to open.
16. **Multi-row changes are transactional.** Token issue/status, shift open/close, lab order plus charges, daily-record totals, and backup/restore commit atomically or roll back.
17. **Typed errors cross the boundary.** `AppError`/`ApiError` normalize to `{ code, message }`, with `patientIds` attached to `PATIENT_CONFLICT`, `PATIENT_EXISTS` and `PHONE_IN_USE`; wrappers preserve codes for the UI.
18. **One shared database, no cloud.** The host's SQLite file lives at `%APPDATA%/bismi-complex-hospital/bismi.db` on Windows (`~/.local/share/bismi-complex-hospital/bismi.db` elsewhere). Desktops configured with `server.url` and phone browsers talk to that host's HTTP door, so one dataset and one session table are shared across the LAN. No cloud sync and no external messaging.

### Money and daily books (19–28)

19. One `daily_record` per `business_date`, enforced by UNIQUE. It is created in `draft` status on first open; `finalized` days are locked.
20. All money math uses integer paisa. `opening_balance_paise + total_income_paise - total_expense_paise - total_payroll_paise = closing_balance_paise` always holds; the service uses `debug_assert!` in debug and returns `AppError::InvariantViolated` in release.
21. `opening_balance_paise` comes from the previous day's `closing_balance_paise` when present, otherwise from the sum of `opening_cash_paise` across that date's shifts, otherwise 0.
22. `total_income_paise` is the sum of every `payments` row of that date's shifts (reversals are negative rows) plus every `incomes` row received on that date. Unpaid balances are receivables, never income.
23. `total_expense_paise` is the sum of `expenses.amount_paise` where `spent_on = business_date`.
24. `total_payroll_paise` is the sum of `salary_payments.amount_paise` where `paid_on = business_date`.
25. Finalizing requires all shifts for that date closed; otherwise return `OPEN_SHIFTS_EXIST` with the offending IDs. Reopening is allowed but requires `reopened_at` and `reopened_reason`.
26. Payroll is one payment per staff member per `YYYY-MM`; duplicates are rejected with `PAYMENT_ALREADY_EXISTS`.
27. Staff and doctors are deactivated, never hard-deleted.
28. Daily-record totals are frozen at finalization. Late entries require an explicit reopen, edit, and re-finalize; finalized rows are never silently recomputed.

**Money-row mutations.** A charge or visit that ever had a payment is never hard-deleted (`CHARGE_ALREADY_PAID`, `VISIT_HAS_PAYMENTS`); see [Payments](#payments) for voiding and reversals. Queue cancellation refuses an invoiced visit with `INVOICE_ALREADY_ISSUED`, keeps paid charges on the ledger, and records `visit.cancel` plus one `visit_charge.void` per voided charge in the same transaction. Lab refusal applies the same invoice guard and audits its unpaid-charge void. Charge creates/deletes and visit deletion record `visit_charge.create`, `visit_charge.delete`, and `visit.delete` with the authenticated actor.

**Finalized days.** `visit_service::assert_day_mutable` checks the invoice marker and the visit's `business_date` before any money row changes; `assert_money_mutable_on` adds visit status/shift checks for desk-side create/delete paths. Charges, invoices, queue cancellations, and lab charge voids all return `DAY_FINALIZED` after finalization until the day is reopened. Finalize/reopen/notes writes record `daily_record.finalize`, `daily_record.reopen`, and `daily_record.notes_updated` with the authenticated actor. The Day Book PDF refreshes draft totals before rendering but never mutates finalized totals.

**Money-write audit trail.** Every create/delete of income, expenses, and payroll records `income.create`/`income.delete`, `expense.create`/`expense.delete`, and `salary_payment.create`/`salary_payment.delete` inside the same transaction. Pharmacy purchase/sale movements additionally record the linked `expense.create` or `income.create` plus `pharmacy.movement`. Shift open/close record `shift.open`/`shift.close` with the operator from the authenticated session. Invoice issuance uses the single canonical event name `invoice.issue` (`audit_service::INVOICE_ISSUE`); no `invoice.issued` events remain.

**Frontend invalidation.** All money, visit, queue, lab-charge, reception, consultation, shift and day-lifecycle mutations call `invalidateFinancialViews` from `src/shared/lib/query-invalidation.ts`. That single helper invalidates the queue, visits, invoices, payments, income, expenses, payroll, pharmacy, daily records, dashboard, shifts, global search and audit-log roots, so a committed mutation cannot leave a stale money view behind.

### Clinical, pharmacy, and records (29–37)

29. Patients are picked, not typed into visits. Creation never merges: a known CNIC is refused (`PATIENT_EXISTS`), a known phone asks "same person?" (`PHONE_IN_USE`), and the same name without either identifier creates a new patient.
30. `visits.patient_id` is nullable only for legacy backfill. Backfill matches by phone when present, otherwise by `(name, gender, age)`. Legacy `patient_name`, `patient_phone`, `patient_age`, and `patient_gender` columns remain for compatibility; new code reads the patient record.
31. Prescriptions, lab orders, and pharmacy sales to a visit are tied to that visit. Walk-in pharmacy sales are allowed without a visit but create an `incomes` row, never a `visit_charge`.
32. Creating a lab order creates one unpaid `visit_charge` per test at catalog price and category `lab`. A profile is a named panel: the server expands `profile_ids` into active member tests before validating and charging, and a profile's displayed price is the sum of its active tests. Clinical records and billing stay decoupled: editing or deleting a charge never edits the lab order, and cancelling an order leaves its charges for manual cleanup. Doctor and lab payloads omit every `pricePaise` field, including profile prices.
33. A pharmacy sale to a visit creates one consolidated `pharmacy` charge; a walk-in sale creates one `pharmacy-walk-in` income row. A purchase creates one `[Pharmacy]` `supplies` expense row. Stock is checked and decremented inside one transaction with a conditional `UPDATE`, so concurrent last-unit sales cannot both succeed.
34. Invoice numbers are assigned exactly once when a visit becomes `completed`, in the same transaction as the status change. Format is `{prefix}-{YYYYMMDD}-{seq:04}`; prefix comes from settings (default `BCH`), the sequence resets daily, and numbers are never reissued. Migration `017_invoice_sequences.sql` stores the last suffix per business date, so even a raw deletion of an invoiced visit cannot free a number for reuse. `invoice_number IS NOT NULL` freezes the visit against status, charge, and deletion changes.
35. Backup is mandatory. `VACUUM INTO` writes `bismi_backup_{YYYYMMDD_HHMMSS_mmm}.db` to a user-chosen folder. Restore validates the candidate with `quick_check`, first writes `bismi_pre_restore_{YYYYMMDD_HHMMSS_mmm}.db`, then atomically replaces the live DB, re-runs migrations, and reports the safety backup path.
36. Only high-stakes events go to `audit_log`: invoice issue, queue token issue/call/status changes, settings changes, backup/restore, and the lifecycle events recorded by services. Routine CRUD is not audited.
36a. **Emergency trolley** (migration `030_emergency_trolley.sql`, `services/trolley_service.rs`) is a third inventory stream with its own tables (`trolley_items`, `trolley_stock` per batch, `trolley_consumption`, `trolley_restocks`); it never shares `pharmacy_items`. Every restock needs a batch and a future expiry and moves stock off a main-pharmacy item through `pharmacy_service::record_movement_in` (an `adjustment`, reason `trolley-restock: …`) in the same transaction. Usable stock excludes expired batches; an expired batch can only be disposed (all of it, notes required), never consumed (`BATCH_EXPIRED`). Use on a visit adds a `pharmacy` charge at the source item's sale price through `visit_service::add_charge_in`; use outside a visit needs a patient name and bills nothing. `qty >= 0` is a CHECK and every decrement is a guarded `UPDATE`.
36b. **Night pharmacy** (migration `031_night_pharmacy.sql`, `services/night_pharmacy_service.rs`) is a time-based 23:00 → 08:00 cycle with its own tables, never the `shifts` table. Opening moves stock off main-pharmacy items (adjustment through `pharmacy_service::record_movement_in`) into night batches that copy the main batch number and expiry; closing returns the rest with `return` movements and discards only expired batches. Every dispense needs an open cycle. See **Night pharmacy cycle** below.
37. PDFs are generated **only in Rust** via `printpdf` in `src-tauri/src/reports/pdf.rs`, using the bundled DejaVu font. Tauri opens the generated file path; web opens the same document as authenticated bytes. JavaScript never builds a PDF.

**Doctor scope.** `doctor_scope::ensure_visit_access` is the single service-layer rule for doctor-owned clinical data: a linked doctor may only read or write visits assigned to their `doctor_id`, and an unlinked doctor account sees nothing. Lab order creation, prescription create/update/delete, consultation save, print readiness, and IPD bed-transfer reads all enforce it on both front doors. A doctor also cannot attribute a prescription to another doctor. Reading a patient's record is wider: `doctor_scope::read_scope` / `ensure_patient_read` / `ensure_visit_read` let a linked doctor read every patient (search, history, consultation notes, patient prescriptions, lab orders and IV orders) while `clinical.doctors_see_all_patients` is on, which is the default (Settings → Doctors). Off restores own-patients-only. Writes always use `ensure_visit_access`. Admin, reception, lab, pharmacy, and accountant roles remain global where their capability allows, and clinical payloads still omit every billing field.

### Six roles, queue, print readiness, and LAN (38–50)

38. The only roles are `admin`, `reception`, `doctor`, `lab`, `pharmacy`, and `accountant`. `auth.rs` defines the canonical lists; the frontend map is for route gating only.
39. No users are seeded. First-run setup creates the sole `admin`; a second setup attempt returns `SETUP_ALREADY_DONE`. Passwords are Argon2id PHC hashes, 8–128 characters with at least one letter and one digit. Usernames are case-insensitively unique (`USERNAME_TAKEN`), and passwords are never logged.
40. A session expires after 12 hours of inactivity and is hard-capped at 7 days from creation. Authorized calls check expiry on every request but persist `last_seen_at`/`expires_at` at most once a minute, so LAN polling does not turn reads into writes. The token is stored in `tauri-plugin-store` on desktop and `localStorage` on web; `SESSION_EXPIRED`/`UNAUTHORIZED` clears it, dispatches `bch:session-expired`, and redirects to `/login`.
41. Password change, admin password reset, user update, and deactivation invalidate that user's sessions. At least one active admin must always remain, and nobody can demote or deactivate themselves.
42. A patient CNIC, when present, must match `#####-#######-#`. Desk creation requires either a CNIC or an explicit walk-in reason (`No CNIC available (walk-in)`). Legacy null CNICs remain valid.
43. Conflict detection runs on phone (digits-only key) and CNIC. If the two keys match *different* patient IDs, return `PATIENT_CONFLICT` with both IDs; never auto-merge.
44. Queue tokens restart at `T-001` for every doctor on each `business_date`, labelled `T-` plus a zero-padded number, with `UNIQUE (business_date, doctor_id, token_number)` since migration 16. Cancelled or skipped numbers are never reused.
45. Token states are strict: `waiting → in_consult | skipped | cancelled`, then `in_consult → done`; `skipped → waiting` is the desk-only unskip. Consult transitions (`in_consult`, `done`, `recall`) are doctor/admin only; `cancel`/`skip`/`unskip` are reception/admin only; doctors act only on their own tokens.
46. `/queue-display` is a public SPA screen, optionally a second Tauri window labelled `queue-display`. It polls every 5 seconds, shows first names by default, and uses `queue.show_full_name` for full names. It exposes no contact details, charges, or revenue.
47. Refusing a lab test soft-voids the linked **unpaid** `visit_charge` in the same transaction (`voided_at`/`voided_reason`); paid charges remain billable. Nothing is deleted, and the refusal is audited.
48. A consolidated print packet is ready only when the consultation has `completed_at` set and every non-refused lab item is `completed`/`refused`. Packet order is prescription → lab report → invoice. This is a reception-only front-desk operation; admin retains superuser access, and doctor/lab never print billing.
49. Doctor and lab are clinical roles: they get `FORBIDDEN` on `list_expenses`, and lab gets `FORBIDDEN` on `create_visit`. Doctor/lab never see billing amounts, charges, or revenues.
50. The LAN HTTP door is a trusted-LAN convenience, not an internet service: install the hospital CA to get HTTPS on `bismi.local`, never expose port `3777` to the internet, and treat the plain-HTTP fallback as a temporary setup mode. See [LAN trust](#lan-trust).
51. Inpatient stays use `wards`, `beds`, `admissions`, and `bed_transfers`; admitting sets `visits.visit_type = 'ipd'` when a visit is linked. One active stay per patient and per bed is enforced by partial unique indexes and conditional transactions. Discharge frees the bed and transfer closes the old stay, opens a new one, records the move, and keeps one active stay. Ward/bed/stay changes are front-desk only; clinical roles may read the board, but doctor reads omit bed and stay rates just as clinical visit reads omit charges.
52. IV medication is recorded on an existing visit by a prescriber; each note carries `requires_ipd` and never stores a price. The doctor queue offers the recording dialog, and reception converts a pending IV note to an indoor stay through the IPD page's **IV → IPD** tab. `iv_service::convert_to_ipd` requires a real IV note and delegates admission to `ipd_service::admit`, so bed availability, one-active-stay and doctor-scope invariants are unchanged.

## Roles and authority

`src-tauri/src/auth.rs` maps every command to one capability. `roles`, `role_permissions`, `role_service` and `role_repo` define which role codes have which capabilities; `src/features/auth/lib/roles.ts` and `src/features/auth/lib/permissions.ts` mirror the matrix for UI route gating only.

A role has two separate facts:

- **`profile`** — fixed safety profile (`admin`, `reception`, `doctor`, `lab`, `pharmacy`, `accountant`). It controls immutable service scoping and redaction. It cannot be edited.
- **`code` / `label` / `permissions`** — editable definition. `users.role` stores the code; `SessionUser` carries `role` (profile), `roleCode`, `roleLabel` and the live permission list.

Every authorized call re-reads the user and its role permissions, then checks both the stored permission and the profile ceiling. Role edits therefore take effect on the next server call without re-login. Unknown or deleted role codes are default-deny; the `admin` role is immutable and always has every capability; custom roles cannot use the `admin` profile; deactivating a role with active users is rejected.

| Capability group | Intended work |
| --- | --- |
| `authenticated` | Sign in and read own account/doctor list |
| `admin` | Settings, audit, backup, user/doctor/staff CRUD, shift lifecycle and shift types, roles, all deletions |
| `desk` | Patient/visit registration, charges, queue issue/status, print inbox, IPD changes |
| `finance` | Invoices, income, expenses, daily records and dashboard. Payroll and generated reports require `admin` as well. |
| `clinical_read` | Patient/visit reads, consultations read, IPD board read |
| `prescriber` | Lab orders and prescriptions |
| `lab` | Lab tests, results, refusals, print approvals |
| `lab_read` | Lab test/order reads |
| `pharmacy` | Pharmacy items and stock movements |
| `queue` | Queue and grouped board reads |
| `consult` | Consultations, token calls/done, doctor duty |
| `doctor_read` | Doctor notifications |
| `print_request` | Prescription/lab report print jobs |
| `duty` | Doctor duty flag |

| Area / commands | Capability |
| --- | --- |
| Settings, audit log, backup/restore, daily-record finalize/reopen/notes, doctor/staff/user CRUD, lab test create/update, delete shift, `list_attendance` (date range), shift-type CRUD, delete visit/charge/expense/income, `delete_roster_entry`, role definitions, all payroll commands and generated reports | `admin` |
| Create/update patient, `check_patient_identity`, `get_patient_open_visit`, `generate_patient_summary`, create visit, set visit status, add charges, `attendance_roster`, `create_shift_close_otp`, `list_roster`, `get_week_roster`, `save_roster_entry`, `bulk_assign_roster`, issue token, `print_packet`, `list_print_inbox`, `poll_print_request`, `mark_printed`, `generate_print_request_pdf`, `save_print_request_pdf`, `print_print_request_pdf`, ward/bed CRUD, admit/discharge/transfer | `desk` |
| Daily-record reads, dashboard, create expenses/incomes, invoices/receipts, global search, shift reads, payment reads (`get_charge_state`, `list_charge_payments`, `list_visit_payments`, `list_payments`, `get_payments_summary`, `get_shift_close_summary`) | `finance` |
| `record_payment`, `reverse_payment`, `void_visit_charge`, `get_payment_preferences`, `generate_raast_qr` | `desk` |
| Patient/visit reads, `get_consultation`, `get_print_readiness`, IPD reads | `clinical_read` |
| `create_lab_order` and all prescription commands | `prescriber` |
| `set_lab_order_status`, `record_lab_result`, `refuse_lab_item`, print approvals | `lab` |
| Lab test and order reads | `lab_read` |
| Pharmacy items, low-stock count, stock movements | `pharmacy` |
| Emergency trolley: items, batches, restock, consume, dispose, status, activity, restock sources, visit options | `pharmacy` or `desk` |
| `seed_trolley_items` | `admin` |
| Night pharmacy: status, stock, open/close in the window, dispense, discard, cycles, discrepancies | `pharmacy` or `desk` |
| Night items: create, update, copy from main, candidates | `pharmacy` |
| `force_open_night_cycle`, `force_close_night_cycle`, `generate_night_pharmacy_report` | `admin` |
| `list_queue`, `set_token_status` | `queue` |
| `call_next_token`, `save_consultation`, `mark_token_done` | `consult` |
| `set_doctor_duty` | `duty` |
| Doctor notifications | `doctor_read` |
| `request_print` | `print_request` |
| `open_shift`, `pause_shift`, `resume_shift`, `close_shift`, `resume_orphaned_shift`, `close_orphaned_shift` (non-admins pass a station `qrCode`, or an OTP only while `qr_attendance.otp_fallback` is on; only their own shift; cashless recovery close admin only) | `desk`, `pharmacy` or `finance` (`SHIFT_ROLES`) |
| `issue_attendance_qr` | `desk` |
| `list_attendance_overrides`, `decide_attendance_override` | `admin` |
| `get_shift_state` (owner, admin or finance), `list_shift_work` (admins all, others their own) | `authenticated` |
| `list_doctors`, `change_password`, `list_shift_definitions`, `check_in` (refused with `QR_REQUIRED` while QR is on, except admin and the station host), `check_out` (OTP fallback only), `scan_attendance_qr`, `get_my_attendance_state`, `get_attendance_qr_settings`, `request_attendance_override`, `cancel_attendance_override`, `get_my_attendance`, `get_my_roster`, `get_today_roster`, notification center reads | `authenticated` |

Consequences worth stating plainly: **doctor and lab profiles can never receive `finance`, `desk` or `admin`**, even if a client sends those flags. `list_expenses` and `create_visit` return `FORBIDDEN` for those profiles, and clinical DTOs omit invoice numbers, totals and charges entirely. Frontend paths combine the fixed profile with live capabilities: `/queue` needs desk, `/doctor/queue` needs queue, and `/settings` needs admin.

## Permissions layer

Migration 042 (v46). Roles stay exactly as above; permissions are a **second, additive gate**. A wired
command runs the capability (role) check first, then the permission check, and **both must pass**.
Never replace a `require_any` with a permission check.

```
            ┌─ users.role ─▶ roles.profile ─▶ role_default_permissions ─┐
 SessionUser┤                                                           ├─▶ has_permission?
            └─ users.id ───────────────────▶ user_permissions (grants) ─┘
            (profile = admin ⇒ always true; never stored, never revocable)
```

- **Tables.** `permissions` (fixed catalogue of 60, by category, `sensitive` flag), `user_permissions`
  (per-user grants), `role_default_permissions` (keyed by role *profile*, not role code),
  `permission_audit` (append-only by trigger; each row names one user **or** one role).
- **Check.** `permission_service::has_in` → admin ⇒ true; else one query: a user grant or the profile's
  default. `require` returns `PERMISSION_DENIED` (403) with the permission's wording.
- **Wiring.** `auth::permissions::permission_for(command)` is the table; the HTTP dispatcher applies it
  after the capability check, and the Tauri commands call `auth::require_with(state, CAPS, "perm")`.
  Wired today: `record_payment` (+ `collect_bulk_payments`), `void_charge`, `reverse_payment`,
  `finalize_day` (finalize/reopen day), `cross_match` (`match_blood_units`), `verify_crossmatch`,
  `manage_users` (user CRUD + reset password), `manage_settings` (`set_setting`, PDF engine/template
  writes), `manage_permissions`, `backup_restore`, `export_data` (generated PDF reports),
  `edit_patients` (`update_patient`). `delete_patients` is seeded but there is no patient delete
  command. The other permissions are catalogue only until wired.
- **Seed = today's behaviour.** A wired permission is a default for every profile whose capability
  ceiling reaches its command (test `seeded_defaults_keep_every_role_able_to_do_what_it_does_today`),
  so the upgrade changes nothing. Add a command to `permission_for` only together with its defaults.
- **What a grant can and cannot do.** Because both gates must pass, a grant never lifts a user past
  their role's capabilities or profile ceiling (a doctor can never reach money). Grants matter where
  the role already reaches the command: after a role default is revoked, a grant gives it back to
  named people.
- **Commands.** `list_permissions`, `get_user_permissions(userId)` (own, or anyone's for admin) —
  all roles. Admin + `manage_permissions`: `grant_permission`, `revoke_user_grant` (user grants only),
  `revoke_role_default`, `restore_role_default` (refused for admin: `ADMIN_IMPLICIT`). Admin:
  `list_role_default_permissions`, `list_permission_audit(userId?, permission?, dateFrom?, dateTo?)`.
  Every change writes `permission_audit` and `audit_log` (`permission.granted|revoked`).
- **Effect is immediate.** Checks read the database per call; the next action after a revoke fails.

Examples:

- *Give one reception user something extra:* Settings → Permissions → User overrides → pick the user →
  Grant new permission → pick it, add a note → Grant.
- *Take payments away from every reception login except the head cashier:* Role defaults → Reception →
  untick "Record payments" → confirm twice; then User overrides → head cashier → grant `record_payment`.

**Warning:** revoking a role default affects **every** user of that profile at once (custom role codes
on the same profile included). The UI asks twice; prefer user overrides for exceptions.

UI: `src/features/permissions/` (`usePermission`, `<RequirePermission>` — shows the action disabled
with a tooltip, never hidden), Settings → Permissions (`/settings/permissions`). Flutter:
`features/permissions/` (`myPermissionsProvider`, `hasPermissionProvider`, `PermissionGate`),
Profile → My permissions.

## Authentication and sessions

- `GET /api/auth/status` is a public liveness probe whose body is exactly `{"ok":true}` (no IP, version or schema). `GET /api/auth/session` (LAN-only) and `get_auth_status` report `hasUsers`, `currentUser`, and `mustChangePassword`; setup/login/logout/change-password/restore have dedicated routes on both doors.
- Usernames are 3–30 characters (letters, digits, `.`, `_`, `-`), trimmed and compared case-insensitively; duplicates are rejected with `USERNAME_TAKEN`. The `users` table has a `UNIQUE COLLATE NOCASE` constraint as the final guard.
- Passwords are hashed with Argon2id and stored as PHC strings in `users.password_hash`; the hash is never serialized to the frontend, and plaintext passwords are never logged.
- Sessions are persisted in the `sessions` table. Desktop keeps the active token in `tauri-plugin-store` and restores it into `AppState.session`; web sends it as an `Authorization: Bearer …` header on every request via `httpCall()`.
- Every authorized Tauri command or HTTP dispatcher call re-reads the user and role permissions, checks the capability and profile ceiling, rejects inactive accounts, and refreshes `last_seen_at`/`expires_at` within the 12-hour inactivity window and 7-day hard cap.
- On `SESSION_EXPIRED` or `UNAUTHORIZED`, `apiCall()` clears the stored token and dispatches `SESSION_EXPIRED_EVENT`; `AuthProvider` clears the current user and `RequireAuth` navigates to `/login`.
- Changing a password, resetting one, updating a user, or deactivating a user invalidates that user's sessions immediately.

## Patients and CNIC

CNIC is validated as `#####-#######-#`. Desk creation requires a CNIC or an explicit walk-in reason; internal auto-created walk-ins record the standard reason. Legacy patients with `NULL` CNIC stay valid, and changing or clearing a previously real CNIC is admin-only, with a reason and an audit row.

Phone keys keep digits only, so `0300-1234567` and `03001234567` match. CNIC keys use the same digits-only normalization. `+92`, `0092` and `0` spellings of a phone are one number. At the desk a matching CNIC is refused and a matching phone asks first; the lab counter reuses a known CNIC but also asks about a phone. Conflicting phone and CNIC matches return `PATIENT_CONFLICT` with both IDs in `patientIds`, and the UI must ask a human to choose — never auto-merge.

## Queue and waiting-room display

`issue_token` allocates the next number for the business date inside a transaction; numbers are never reused after cancel or skip. It also assigns the doctor to the visit and writes a `token_issued` handoff notification to that doctor's feed. A doctor must be active **and** explicitly on duty (migration `012_doctor_duty_notifications.sql`); the visit's shift must still be open and its business date must match the requested date. `call_next_token` atomically takes the oldest `waiting` token for a doctor. `set_token_status` enforces both the role gate and the state machine, writing a conditional `UPDATE` so two clerks cannot both win the same transition.

The public screen lives at `/queue-display` and can be opened as a second Tauri window (`queue-display` label) or a browser tab. It uses `get_queue_display` (`/api/queue/display` over HTTP), which is deliberately outside bearer auth and the generic dispatcher. TanStack Query polls it every 5 seconds in the background. Names default to first name only; `queue.show_full_name = true` switches to full names. The payload contains token, first/full name, doctor, and status only.

## Lab refusal and print readiness

Each `lab_order_items` row created after version 8 stores the id of the `visit_charges` row it created. Refusing a test marks the item with `refused_at`/`refused_reason` and soft-voids only that linked unpaid charge in the same transaction. Paid charges remain collectable; no clinical or billing row is deleted; the refusal is written to `audit_log` as `LAB_RESULT_REFUSED`. A refused item rejects later result entry with `LAB_ITEM_REFUSED`; refusing twice returns `LAB_ALREADY_REFUSED`; refusing an item with a recorded result returns `LAB_RESULT_RECORDED` so a signed result is never erased. Every financial aggregate filters `voided_at IS NULL`, so a voided charge cannot reappear in invoices, dashboards, day books, or reports.

Consultations are saved by doctors (or admins) against a visit; a doctor can only save their own linked `doctorId`. Completing one sets `completed_at` and moves the matching token from `in_consult` to `done` in one transaction. Completion is final: a conditional `DO UPDATE ... WHERE completed_at IS NULL` makes `CONSULTATION_COMPLETED` race-safe. `get_print_readiness` derives readiness from that sign-off plus every non-refused lab item on active orders, and prints no billing data itself.

A print packet is ready only when the consultation has `completed_at` and every non-refused lab item on a non-cancelled order is `completed` or `refused`. Cancelled orders are excluded from both readiness and the PDF, so the document can never contain pending work that was declared ready. The consolidated packet prints prescription → lab report → invoice; an unissued invoice returns `INVOICE_NOT_ISSUED` and an unready visit returns `PRINT_NOT_READY` with the blocking reasons. It is a reception-only front-desk action (admin retains superuser access), so clinical staff cannot trigger billing output. Tauri calls `print_packet` and opens the generated path; web calls the bearer-authenticated `GET /api/print-packet/{visitId}` route. Both paths call the same readiness check and PDF builder, produce byte-identical documents, and use `DESK_ROLES`.

**Reception print inbox.** Doctors submit `prescription` jobs from the doctor queue; lab staff submit `lab_report` jobs from completed lab orders. `request_print` is role-gated at the matrix and again by kind inside the service, and a doctor can only submit a visit linked to their own `doctorId`. Prescriptions and invoices are auto-approved; lab reports and packets wait for lab approval. `list_print_inbox` returns only `approved`/`printed` jobs, unprinted first and then newest first, including reprints. The browser downloads the PDF from the desk-only `GET /api/print-request/{id}/pdf` route; the desktop opens `generate_print_request_pdf`. Both call the same `ensure_printable` guard and PDF builders. Prescription and lab-report PDFs contain no prices, charges, or invoice totals; only the invoice and packet builders emit money. Their free-text fields use A4 word wrapping in `reports/pdf/text.rs`, so long complaints, advice, medicine instructions and lab notes are never silently truncated. (The pdfme lab report does shorten notes and marks it with "…"; see Lab report printing.)

**A4 save and physical print.** For released `prescription`/`lab_report` jobs, the desktop can save through a native `.pdf` dialog (`save_print_request_pdf`) or send the generated A4 document to the OS print spooler (`print_print_request_pdf`), which marks the job printed only after spooling succeeds. Both commands are desk-only and are intentionally absent from the HTTP dispatcher: a LAN phone receives bytes only and cannot drive the host printer or choose a host path. `print_delivery::save_clinical_pdf` re-checks kind and printability before writing bytes; neither path adds billing data to clinical PDFs.

**Desk printing and report styling.** A local Tauri host spools 80mm token slips and invoice receipts through `print_delivery::{print_token_slip, print_invoice_receipt, print_invoice_document}`; a print is marked only after the spool command exits successfully, and LAN browsers download the same PDF bytes from named routes. `print.auto_token_slip` defaults to true, and `print.invoice_format` (`80mm` or `half-a4`) is a default that billing screens can override per invoice. All A4/half-A4 documents share `reports/pdf.rs` design primitives (header band, accent sections, summary cards, alternating table rows, status badges); clinical sheets still omit every money field.

## PDF generation

### Developer credit

Developer credit is injected via renderPdf() before template generation. Controlled by
settings.branding.credit_enabled (default true). Format supports {username} and {website}
placeholders. Excluded on clinical/legal documents (cross-match, transfusion, safety checklist,
blood issue slip) for audit cleanliness.

- **One rule, two engines.** `services/branding_service.rs` turns the `branding.*` settings into
  the text (`format_credit`) and holds `EXCLUDED_KINDS`. `get_pdf_template` returns it as
  `credit` (null when off or excluded); `renderPdf` / `generatePdfBytes` hand it to
  `withDeveloperCredit` (`src/shared/lib/pdfCredit.ts`), which deep-copies the laid-out template
  and appends a read-only text schema: A4 every page, 7 pt, 6 mm from the bottom under the page
  number (6 pt at 3 mm if something sits that low); 80 mm the page grows 4 mm and the 6 pt
  credit takes that strip. Colour `#9CA3AF`.
- **Rust builders** (kinds still on printpdf): `report_service::branded` sets
  `PdfReport::set_credit` from settings and `page_footers` draws it under "Page X of Y" on every
  page; the ultrasound report sets it directly. Thermal slips (token, invoice receipt, IV slip,
  OT booking) use `ThermalDoc::with_credit`, which adds 4 mm to the page height, never width.
  Cross-match, transfusion and safety-checklist builders call `set_credit(None)`; the blood issue
  slip never adds it.
- ESC/POS output sent straight to the thermal printer is not a PDF and carries no credit.
- Settings → Branding (`BrandingSettingsTab`): toggle, username, website, format, live preview
  (`features/settings/lib/developerCredit.ts` mirrors `format_credit`) and "Preview sample"
  (pdfme prescription + token with the unsaved values). `node scripts/verify-pdf-templates.mjs
  --credit "…"` renders every pdfme kind with the credit.

## Lab report printing

The pdfme `lab_report_a4` template assumes **pre-printed letterhead**: no hospital name, address, logo, header or footer, and the top 55 mm of page 1 stay blank. Only page 1 is on letterhead, so later pages start at 15 mm with "Continued from page N". The only text below the body is "Page X of Y".

- **Template and layout.** `scripts/lab-report-builtin.mjs` generates the JSON. The patient block, signature block and page number sit where they print; the elements from `categoryBand` down are style samples. `src/shared/lib/labReport/expand.ts` repeats them per category, profile and test and returns finished pages, so fonts, column widths and the top reserve stay tunable in the designer. Keep the element names: a template without them renders as plain pdfme.
- **Page breaks.** A category that fits on a page is kept whole; otherwise it splits between test rows and repeats its header with "(continued)". Rows are 5 mm; a row grows only for a note or when its text would be cut off. The signature takes a page of its own when the last page has no room.
- **Input.** Flat fields plus `tests` (array or JSON text), validated in `labReport/data.ts`. Flags come from the input or from `refMin`/`refMax`; no range or no number means no flag. A test with at least one earlier result gets a sparkline and a chart.
- **Result notes** (`labReport/notes.ts`) print in italics under the test name, 3 mm per line: at most two lines of 80 characters, with "…" where text was left out. Blank notes add nothing.
- **Signatory.** `lab.pathologist_name` and `lab.pathologist_pmdc` (Settings → Lab). Without a name the block says only "Pathologist".
- **Data.** `getLabReportData` merges the order, visit, patient, catalog, profiles and the patient's earlier completed orders from existing endpoints. The date is the day the order was completed. Positive/negative tests print `Expected: Negative` and text tests print no reference, because their `textRange` lists the possible answers. The Rust table (`report_service/lab_table.rs`) follows the same rule.
- **Plain paper.** `show_hospital_header: true` with `hospital_name`/`hospital_address` prints them in the reserve. Default off.
- **Fonts.** Source Sans 3 (SIL OFL, licence beside the files). Its default figures are tabular. If a file cannot be loaded, pdfme's built-in Roboto is used.
- **Dispatch.** `labReport/print.ts::generateLabReport` reads `pdf.engine.lab_report_a4` (`pdfme` since migration 026). Open, Save PDF and Print A4 in the print inbox use it; the desktop passes the bytes to `save_print_request_pdf`/`print_print_request_pdf`, which re-check the release and accept them for lab reports and prescriptions only. Set the engine to `printpdf` in Settings → Templates to go back to Rust `build_lab_report`.
- **Still on Rust.** The visit packet and whole-visit requests without an order id.
- **Letterhead check.** Letterhead-aware, 55 mm top reserve, verified at [X] mm on [date]: **not yet measured on paper.** Print on the real letterhead, adjust the reserve in the designer if it is off by more than 5 mm, then fill this in.

## IV pharmacy slip

The doctor orders IV in the consult; the patient carries an 80mm slip from reception to the
pharmacy, which dispenses against it. One combined slip lists every IV order on the visit.

- **No prices.** The slip travels with the patient; money stays on the invoice.
- **Parsing.** IV orders are stored as `medicineName = "fluid + additive + …"`, `dosage = volume`,
  `frequency = "rate over duration"`. `iv_slip::parse_item` takes them apart; the SPA mirrors the
  wording in `features/iv/lib/ivSlipInput.ts`.
- **Verification code.** Six characters without look-alikes (no 0/O/1/I/L), random, stored in
  `visits.slip_code` on first print and never changed. Visits have integer ids, so there is no
  UUID to cut it from. The desk sees it on the visit's IV card; the pharmacy compares the two.
- **Printing.** `services/reports/pdf/iv_slip.rs` (+ `iv_slip_print.rs`). The desktop host sends
  ESC/POS to the same thermal printer as token slips (`print.thermal_printer_name`, else the OS
  default) through `print_iv_slip`; a printer problem opens the PDF instead. LAN clients download
  `GET /api/thermal/iv/{visitId}`. Once `pdf.engine.iv_order_80mm` is flipped to `pdfme`, the
  `iv_order_80mm` template (Settings → Templates) draws the PDF. Commands: `get_iv_slip_data`,
  `generate_iv_slip_pdf`, `print_iv_slip`, all `DESK_ROLES`.
- **Phones** do not print. After a consult with an IV order the Flutter app says "Print IV slip at
  reception" with the token.

## Prescription A4

`prescription_a4` (pdfme, `scripts/prescription-builtin.mjs`) is a style-sample template like the
lab report: `src/shared/lib/prescription/expand.ts` lays out the clinical sections, the ℞ mark,
the medicines table (generic name under the brand, light band on every second row, header
repeated on each page), investigations, advice, a boxed follow-up, the signature (last page only)
and "Page X of Y · Generated …" on every page. Sections with no text are left out entirely; no
medicines prints "No medications prescribed" and still signs.

- **Data.** `get_prescription_print_data(visitId)` (`services/prescription_print.rs`,
  `CLINICAL_READ_ROLES`): the newest prescription on the visit, patient details, the visit's
  non-cancelled lab tests as investigations, and the doctor's name, specialty and PMDC number
  (Doctors → Edit). No prices.
- **Generic names** come from `trolley_items`/`night_pharmacy_items` by name, ignoring case. There
  is no drug catalogue, so most medicines print without one.
- **Header.** Off by default (letterhead). Set the `showHospitalHeader` element's content to
  `true` in the designer to print the hospital name and "Prescription" at the top.
- **Dispatch.** `prescription/print.ts::generatePrescription` reads `pdf.engine.prescription_a4`.
  It is still `printpdf`, so print requests keep the Rust builder (every prescription on the visit)
  until staff compare the two and flip the kind. Once flipped, the print inbox renders the
  template and the desktop passes its bytes to `save_print_request_pdf`/`print_print_request_pdf`,
  which spool to the default (desk) printer.

## Consult flow

Reception captures the patient and optional **Reception notes** (`visits.notes`, free text). The doctor opens the consult from their own queue: the doctor id comes from the token (and, for doctors, from `useAuth().user.doctorId`), so no dialog asks for it. `ConsultationDialog` shows the patient and reception notes read-only (`ConsultPatientBlock`) and asks only for the doctor's own fields: **Chief complaints (doctor)**, examination notes, diagnosis, advice and an optional follow-up.

- **Follow-up** (`FollowUpField`): a "Needs follow-up" checkbox, unchecked by default. Unchecked saves `followUpOn = null` with no validation. Checked shows chips (Tomorrow / In 3 days / In 1 week / In 2 weeks / In 1 month / Custom); Custom opens the shared `DatePicker` (shadcn Calendar in a Popover, Monday week start, past dates disabled, `dd MMM yyyy` display). `consultations.follow_up_on` and `prescriptions.follow_up_on` are nullable `TEXT`.
- **Saving**: a sticky action bar (Cancel · Save draft · Complete consult, safe-area aware). Drafts autosave silently after 20s of idle edits (each save writes an audit row, so the interval stays long) and the bar shows "Last saved Ns ago". Server data loads into the form once per visit so refetches never overwrite typing.
- **Prescription**: completing the consult opens `PrescriptionDialog` with the token's doctor. When the consultation has notes, complaints/diagnosis/advice/follow-up are shown read-only and copied into the prescription on save; only medicines are entered. The doctor picker appears only for non-doctor users with no known doctor.
- **Dialogs**: form dialogs use `useGuardedClose` — overlay clicks never close them, Esc/Cancel ask "Unsaved changes?" when dirty, fields are disabled while a manual save runs.
- **PDF**: the prescription and print-packet builders print a `Follow-up: 28 Nov 2025` line only when `follow_up_on` is set.

## Gynec / OB commands

Specialty-gated in `gynec_service::access` (doctor specialty or sub-category contains gyn/obst;
admin passes). Same service for Tauri and HTTP.

| Command | Capability | Notes |
| --- | --- | --- |
| `get_gynec_context`, `get_active_pregnancy`, `list_pregnancies`, `get_obstetric_record`, `get_ultrasound_report`, `list_ultrasounds`, `get_ultrasound_image`, `generate_ultrasound_report` | `GYNEC_READ_ROLES` (clinical read, nursing) | doctors via `doctor_scope::read_scope`; nurses only for patients admitted on their ward |
| `create_pregnancy`, `update_pregnancy`, `close_pregnancy`, `record_delivery`, `record_anc_visit`, `create/update/sign/reopen_ultrasound_report`, `add_ultrasound_images`, `remove_ultrasound_image` | `GYNEC_WRITE_ROLES` (consult) | plus gynec specialty (`GYNEC_SPECIALTY_REQUIRED`); visit writes keep `ensure_visit_access` |
| `get_admission_pregnancy` | `NURSING_ROLES` | ward-scoped, read-only |
| `check_drug_pregnancy_safety`, `check_drugs_pregnancy_safety` | `GYNEC_DRUG_ROLES` | advisory; never blocks a prescription |
| `GET /api/ultrasound-report/{id}` | `GYNEC_READ_ROLES` | LAN download of the A4 report |

## Request flow

```text
ExpensesPage (feature component)
  └─ useExpenses / useCreateExpense (TanStack Query hooks)
      └─ features/expenses/api/expenseApi.ts (Zod parse + z.infer types)
          └─ shared/lib/api.ts :: apiCall()
              ├─ desktop → shared/lib/tauri.ts :: invokeCommand<T>() → Tauri IPC
              └─ web/LAN → shared/lib/http.ts :: httpCall() → /api/<command> + bearer token
```

```text
Tauri command (src-tauri/src/commands/expenses.rs)
  └─ service (src-tauri/src/services/expense_service.rs) — rules + validation
      └─ repository (src-tauri/src/db/repositories/expense_repo.rs) — raw SQL
          └─ rusqlite → %APPDATA%/bismi-complex-hospital/bismi.db

HTTP /api/<command> (src-tauri/src/server/api.rs + dispatch.rs)
  └─ bearer auth → auth::roles_for(command) → same service → same repository
```

`AppState` carries the database path and the desktop session slot. Axum mounts `/api` with permissive CORS and uses the SPA router as fallback; `/api/queue/display`, `/api/print-packet/{visitId}`, and `/api/auth/*` are named explicitly, everything else under `/api` goes through the dispatcher. Named PDF downloads use `apiDownload()` instead of `apiCall()` because the response is bytes rather than JSON.

## Database and migrations

`src-tauri/src/db/migrations.rs` runs scripts in a fixed order with `PRAGMA user_version`; **order, not filename, is authoritative**. Current versions:

| Version | File |
| --- | --- |
| 1 | `001_init.sql` |
| 2 | `002_visits_shifts.sql` |
| 3 | `003_users.sql` |
| 4 | `003_staff_payroll_daily.sql` |
| 5 | `004_clinical_layer.sql` |
| 6 | `005_currency_pkr.sql` |
| 7 | `005_auth_queue_ui.sql` |
| 8 | `006_clinical_links.sql` |
| 9 | `007_ipd_invariants.sql` |
| 10 | `008_lab_profiles.sql` |
| 11 | `009_lab_overhaul.sql` |
| 12 | `010_lab_seed.sql` |
| 13 | `011_print_requests.sql` |
| 14 | `012_doctor_duty_notifications.sql` |
| 15 | `013_printing_settings.sql` |
| 16 | `014_token_sequences.sql` |
| 17 | `015_shift_definitions.sql` |
| 18 | `016_role_permissions.sql` |
| 19 | `017_invoice_sequences.sql` |
| 20 | `018_print_delivery.sql` |
| 21 | `019_iv_recordings.sql` |
| 22–30 | see the header of `migrations.rs` |
| 31 | `027_payments.sql` |
| 32–36 | see the header of `migrations.rs` |
| 37 | `033_print_documents.sql` |

Version 37 adds `visits.slip_code` (the IV slip verification code, unique, issued on first print),
`doctors.pmdc_number` (printed under the prescription signature) and seeds
`pdf.engine.iv_order_80mm = printpdf`.

Version 31 adds the payments ledger and backfills it from `visit_charges.paid_method` (see [Payments](#payments)).

Version 21 adds structured IV medication notes with an `requires_ipd` flag; no money columns are stored. Version 20 enables token auto-print by default and adds the invoice paper-format setting. Version 19 makes invoice numbering durable. Version 18 adds `roles`/`role_permissions`, seeds the six built-in definitions, and rebuilds `users.role` as a foreign key to `roles(code)` instead of a hardcoded `CHECK`; custom roles can now be assigned while the profile ceiling protects clinical redaction. Version 17 rebuilds `shifts` to remove the hardcoded shift-type check. Both rebuild migrations run with foreign keys briefly disabled outside the transaction, then `PRAGMA foreign_key_check` must pass. Version 16 makes token numbering sequential per doctor per business date. Version 9 adds partial unique indexes for one active admission per patient and per bed. Version 8 links each lab item to its created charge (`lab_order_items.charge_id`) and enforces one consultation and one token per visit with unique indexes. Version 7 rebuilds `users` with the six-role check constraint (legacy `manager`/`cashier` become `reception`), adds `sessions`, `visit_tokens`, `consultations`, the `voided_at`/`refused_at` columns, and seeds settings: `server.port=3777`, `server.enabled=true`, `queue.display_message`, `queue.show_full_name=false`. It also adds the IPD tables (`wards`, `beds`, `admissions`, `bed_transfers`) and `visits.visit_type`.

Never edit an applied migration. Add the next numbered file, append it to `MIGRATIONS`, and bump the version through the array length. The SQLite file is gitignored.

## Payments

`payments` is an append-only ledger: one charge, many rows. `services/payment_service.rs` holds the rules, `payment_repo.rs` the SQL. There is no delete, and the only update marks a row as reversed; triggers in `027_payments.sql` refuse anything else.

- **Charge state.** `paid = SUM(amount_paise)` of the charge's rows, `balance = amount − paid`; status is voided, paid (balance ≤ 0), partial or unpaid. `visit_repo` computes it on every read. A free charge is paid and has no rows.
- **Recording** needs the actor's running shift session (the row goes to that shift), a charge that is not voided, a visit that is not cancelled, `0 < amount ≤ balance`, and a reference for every method but cash while `payments.require_reference_for_non_cash` is on. It runs in an immediate transaction, so two desks cannot both collect one balance. It is allowed after the invoice is issued or the visit's shift is closed.
- **Reversal.** The original gets `reversed_at`/`reversed_reason` and a second row with the negative amount and `reversal_of_payment_id` is added in the shift open now (once only, unique index). Because the negative row does the arithmetic, **sums never filter on `reversed_at`**: doing so would count a reversed payment as −amount instead of 0, and would change the day it was received.
- **Dates.** A row belongs to `payments.shift_id`, and the day book uses that shift's `business_date`. `received_at` is UTC and is for display only; `date(received_at)` puts everything before 05:00 in Pakistan on the previous day. Since an open shift is required, a closed or finalized day never changes.
- **Voiding** (`void_visit_charge`, open bills only). With money on the charge the caller must choose `same_method`, `different_method` (with `refundMethod`) or `keep`; otherwise `REFUND_CHOICE_REQUIRED`. Refunds are reversals. Kept money still counts as income and can be reversed later from `/payments`.
- **Cancelling a visit** keeps its payments as income until they are reversed.
- **Backfill.** Each paid legacy charge got one row in its visit's shift (`online` → `bank_transfer`). Legacy totals left out voided charges and cancelled visits, so those got a row plus its reversal, and every historical total is unchanged. `db/payments_migration_tests.rs` checks that against the old queries, and that dropping the table restores the old totals. `visit_charges.paid_method` is deprecated; payments taken after the migration are not written back to it, so a rollback loses sight of them.
- **REST aliases:** `POST /api/payments`, `POST /api/payments/{id}/reverse`, `GET /api/charges/{id}/state`, `GET /api/visits/{id}/payments`, `GET /api/payments/summary?date=`, `POST /api/payments/raast-qr`. All go through the dispatcher.

### Raast QR flow

1. Admin fills Settings → Finance (`raast.*`). Raast cannot be enabled without merchant ID, name and city. **Test QR** makes a Rs 1 code.
2. `CollectPaymentDialog` asks for a code for the typed amount, with reference `V{visit}-C{charge}`.
3. `services/raast_qr.rs` builds the EMVCo payload (tags 00, 01 = dynamic, 27 merchant account, 52–54, 58–60, 62, CRC16-CCITT in 63) and returns it with a PNG data URL.
4. The patient scans and pays. Reception ticks "I confirmed the patient's phone shows payment success", enters the TX ID and records the payment. Nothing is contacted or marked automatically.

The payload has **not** been checked with a bank. Test it with the hospital's bank app before enabling; the merchant account tag is the constant `MERCHANT_ACCOUNT_TAG`. JazzCash and Easypaisa show the number from settings and use the same confirmation.

## Shift lifecycle

Migration `032_shift_sessions.sql` (version 36) made shifts per user. A **shift** is one user's
working period with its own cash drawer; a **session** (`shift_sessions`) is one unbroken stretch
of work inside it. Pause ends the running session, resume starts the next one, close ends the
last. Code: `services/shift_service.rs` (+ `shift_service/`: `open.rs`, `pause.rs`, `close.rs`,
`gate.rs`, `late.rs`, `state.rs`, `worker.rs`, `recovery.rs`, `recover.rs`); SQL in
`db/repositories/shift_repo.rs` (+ `shift_repo/recovery.rs`) and `shift_session_repo.rs`.

```
                 open_shift                 pause_shift / logout* / worker**
  no shift ─────────────────────▶ ACTIVE ─────────────────────────────────────▶ PAUSED
  (or only      new row +          │  ▲   running session ends 'paused'           │  │
  closed rows)  session 1          │  └──── resume_shift | resume_orphaned_shift ─┘  │
     ▲                             │        (new session, paused_at cleared)         │
     │                             │ session ended with no pause                     │
     │                             ▼ (crash, manual DB edit — integrity hole)        │
     │                         ORPHANED ── resume_orphaned_shift ──▶ ACTIVE          │
     │                             │                                                 │
     │  close_shift | close_orphaned_shift: cash + station QR/code, or admin         │
     │  close_orphaned_shift without cash: admin only, reason = notes (forced)       │
     └────────────────────── CLOSED ◀──────────── ACTIVE | PAUSED | ORPHANED ◀───────┘
                             ABANDONED ◀── auto_close_stale_shifts (> 12 h, no OTP)

   *  logout pauses with pause_reason 'logged_out' once the user is signed in nowhere else
   ** the 5-min worker pauses running shifts whose owner has no live sign-in: 'session_expired'
```

**One predicate.** `shift_service::state_of` maps an open row to `active` (a running session),
`paused` (`paused_at` set) or `orphaned` (neither). `get_current_shift` returns it as
`ShiftContext.state`, and `open_shift` refuses any open row with `SHIFT_ALREADY_OPEN` carrying
`data: { existing_shift_id, state, opened_at, business_date, can_resume, can_close }`
(`AppError::WithData`, sent as `data` on both IPC and HTTP). The gate therefore never offers
"Open a shift" to a user the server would refuse; when it somehow does (a stale client), the
form re-reads the shift on that error instead of only showing it.

**Stuck-shift incident (Dec 2026).** Reception signed out, signed back in, saw "Open a shift",
and was refused. The server's gate and open checks were identical (`closed_at IS NULL AND
user_id = ?`) and the database was healthy; the causes were (1) the SPA query cache was not
scoped to the signed-in user — logout invalidated only `auth`, so the next login could render the
previous session's cached `get_current_shift` (e.g. an admin's `null`) until the 30 s refetch —
and the open form only toasted the refusal; (2) logout left the shift running with nobody signed
in, so the next login (and the admin cashier fallback) saw a drawer still "active". Fix: the cache
is cleared on login, logout and expiry (`resetSessionQueries`), logout/expiry pause the shift,
the refusal is structured, and orphaned shifts get `ShiftRecoveryScreen`.

**Recovery.** `resume_orphaned_shift(shiftId)` and `close_orphaned_shift({shiftId,
closingCashPaise, otpCode, adminOverride, notes})` (`SHIFT_ROLES`; owner or admin; refused with
`SHIFT_ACTIVE` for a running shift; never a second running session — `SESSION_ALREADY_RUNNING`).
Both audit `shift.recovered` with the starting state and notify every other active admin
(`shift_recovered`, payload `shift_id`, `action`, `previous_state`; opens `/shifts`). A cash close
reuses `close` (OTP rules unchanged); a cashless close reuses `force_close_shift` (admin only).

- **Who works in shifts.** `SHIFT_ROLES` = desk, pharmacy or finance capability (admin, reception,
  pharmacy, accountant). Doctors and lab never open one; their shell follows the newest open
  shift in the hospital (`get_current_shift` → `shift_service::context_for`).
- **One at a time per user, many per day.** `idx_one_open_shift_per_user` (open or paused) and
  `idx_one_running_session_per_user`. There was never a one-shift-per-date index; the old
  hospital-wide `idx_one_open_shift` is dropped. Two users' shifts on one date are independent.
- **Status** is derived, never stored: `closed_at` set → `closed` (or `abandoned` when
  `close_reason = 'auto'`); `paused_at` set → `paused`; else `open`.
- **Action gate.** `shift_service::require_active_session(user_id)` (and `_named(username)`) returns
  the running session or `SHIFT_PAUSED` / `NO_ACTIVE_SHIFT` ("Open or resume a shift before
  performing this action."). Called by: create visit (`visit_service::create_as`, which also forces
  the actor's shift id), reception visit + token, add charge, record/reverse payment and void
  refunds (`payment_service::open_shift` posts to the actor's shift), expenses, incomes, pharmacy
  movements, trolley restock/consume/dispose, night dispense/discard. Payroll is admin-only and
  admins are its exception. Reads never call it. The night worker and trolley restock call
  `pharmacy_service::record_movement_in` directly, which is not gated.
- **Late opening.** At open, `duty_rosters.start_time` for the user's `staff_id` on the shift's
  business date is compared with local now: `late_minutes = max(0, now − start)`, 0 with no roster
  or a day off. Stored with `scheduled_start_time`.
- **Working hours.** Σ session durations: `shifts.total_worked_minutes` at close,
  `v_user_working_hours` per user per business date across shifts (running sessions count to
  now). Shifts closed before version 36 have no sessions; their total is open → close.
- **Auto-close.** `shift_service::worker::run` (app setup, every 5 min, first tick at startup)
  closes shifts opened more than 12 hours ago: session ended `auto`, `closed_by = 'system'`,
  counted cash NULL, audit `shift.auto_close`.
- **Admin override.** Force pause / resume / close any shift from `/attendance` → Shifts; audit
  `shift.force_pause`, `shift.force_resume`, `shift.force_close` under the admin. A force-paused
  owner sees "Shift paused by {admin}".
- **Upgrade.** Open shifts at migration time get `user_id` from `opened_by` and a first running
  session. A shift whose `opened_by` matches no user has no owner: nobody can work in it, and an
  admin or the sweep closes it.
- **Day book unchanged.** It sums payments by `payments.shift_id → business_date`; sessions are
  never read for money.
- **Sign-out.** IPC `logout` and `POST /api/auth/logout` call `shift_service::pause_after_logout`
  after revoking the token: the running session ends `paused` (note "Paused: signed out"), the
  shift gets `pause_reason = 'logged_out'`, audit `shift.pause`. Skipped while the user still has
  another live sign-in (a phone sign-out never pauses the desk). Failures are logged; logout
  itself never fails. `session_expired` comes from the worker sweep (`pause_signed_out_shifts`).
  `shift_sessions.ended_reason` keeps its CHECK list: these sessions end as `paused`.
- **UI.** `MainLayout`: an orphaned own shift shows `ShiftRecoveryScreen` (Resume · Close with cash
  count · admin: Close without cash); a shift holder with no shift sees `OpenShiftGate`; a paused one sees
  `PausedShiftBanner` app-wide (says "because you signed out" for `logged_out`) (reads work; writes are refused by the server with the message
  above). `ShiftBar`: "{type} shift · worked HH:MM · Pause | Close". `/attendance` → Shifts
  (`list_shift_work`; admins all, others their own) and Reports → Shift history
  (`generate_shift_history_report`, admin).

### QR attendance

Migration `041_qr_attendance.sql` (version 45). The reception PC is the **attendance station**: it
shows a one-time QR (and the same token as a 6-digit code) that a phone scans, or that a desktop
user types, to check in, pause, resume, check out or close a shift. It replaces the OTP for
attendance and shift close; the OTP stays only as a fallback (`qr_attendance.otp_fallback`, off).
Code: `services/qr_attendance_service.rs` (+ `issue.rs`, `scan.rs`, `perform.rs`, `overrides.rs`,
`tests.rs`); SQL `db/repositories/qr_attendance_repo.rs`, `attendance_event_repo.rs`,
`attendance_override_repo.rs`; SPA `features/attendance/components/qr/`, `/attendance-qr`;
Flutter `features/attendance/attendance_scan_screen.dart`.

```
 Reception PC (station, device_id in localStorage)          Staff phone / desktop
 ─────────────────────────────────────────────────          ─────────────────────
 issue_attendance_qr(deviceId) ──▶ qr_attendance_tokens
   token (32 b64url), manual_code (6 digits), expires 60 s
   previous code of this device capped to +5 s
 QR = base64 JSON {type:"bismi_attendance", server,
                   token, device_id, issued_at}
 refetch every refresh_interval (45 s) ◀─────────┐
                                                 │        scan QR │ type code
                                                 │                ▼
                                                 │   scan_attendance_qr {token|code, action?}
                                                 │     1. on hospital LAN (lan_guard) else 403
                                                 │     2. code: ≤ 5 wrong in 10 min else 429
                                                 │     3. state_in → choices; no action and
                                                 │        more than one ⇒ QR_ACTION_REQUIRED
                                                 │        {choices} (token NOT spent)
                                                 │     4. one transaction:
                                                 │        UPDATE qr_attendance_tokens
                                                 │          SET used_at, used_by_user_id, action
                                                 │          WHERE … used_at IS NULL
                                                 │            AND expires_at > datetime('now')
                                                 │          RETURNING id   (0 rows ⇒ USED/EXPIRED)
                                                 │        perform(): check_in | pause | resume |
                                                 │          check_out | shift_close(cash)
                                                 │        attendance_events row (method qr_scan/
                                                 │          qr_code)
 SSE attendance_qr_used (issuer only) ───────────┘◀─ 5. commit, then announce
 → station refetches a fresh code at once
```

- **One use, short life.** Consumption is the single UPDATE above; never SELECT then UPDATE.
  Tokens live ≤ `token_ttl_seconds` (60; refresh is held ≤ ttl − 5) and are purged on issue.
  `tests.rs` races two threads on one token: exactly one wins, the other gets `QR_ALREADY_USED`.
- **Choices** (`scan::choices_for`): not in → Check in (plus Pause/Close if a shift is open);
  in → Pause, then Close shift (shift holders) or Check out; paused → Resume or end. The server
  picks when there is one obvious action (check in, resume); otherwise the phone asks
  "Pause or check out?". A shift holder must close the shift, not just check out (`SHIFT_STILL_OPEN`).
- **Shift close.** `close_shift` / `close_orphaned_shift` take `qrCode`; the close also checks the
  owner out and writes a `shift_close` event. Admins need no proof.
- **Admin override.** A user with no usable QR files `request_attendance_override` (one pending per
  user; admins are notified, `attendance_override_request`). `decide_attendance_override` (admin)
  runs the action in the same transaction with method `admin_override`, audit `attendance.override`.
- **Worked time** comes from `attendance_events` (`attendance_service/worked.rs`): check-in → out
  stretches minus pause gaps, clipped to the local day. Existing `attendance` rows were backfilled.
- **Never remote.** `require_lan` (on) refuses scans from outside the hospital /24; the station
  host itself (loopback) may check in without a code.
- **Settings → Attendance:** `qr_attendance.enabled`, `token_ttl_seconds`, `refresh_interval_seconds`,
  `require_lan`, `otp_fallback`, plus this station's name.

### Shift close reconciliation

Expected cash = opening cash + cash rows of the shift (reversals negative) − expenses linked to the shift. `get_shift_close_summary` feeds the close dialog: expected, counted and variance for cash, then per-method totals to check against statements. The shift-close and day-book PDFs print "Receipts by method".

## Night pharmacy cycle

The night pharmacy covers 23:00 → 08:00, when the main pharmacy is closed. It is tied to the
pharmacy's hours (`night_pharmacy.open_time`, `night_pharmacy.close_time`), not to the hospital's
business shift. A night belongs to the evening it began (`business_date`): anything before the
closing time counts as the previous evening.

| Step | When | What happens |
| --- | --- | --- |
| Open | Worker at `open_time` (auto-open on), or staff within ±30 min, or an admin any time (forced) | For each active night item below `reorder_par`, stock moves from its main item (adjustment, reason `night-restock: …`) into a `night_pharmacy_stock` row with the main `batch_no`, `expiry_on` and source item. Items whose main item has no batch, no expiry, an expired batch, no stock or is inactive are skipped with a warning; short restocks warn. |
| Dispense | While the cycle is open and the main pharmacy is closed (or the cycle was forced) | Oldest expiry first across the item's batches, or one chosen batch. Expired batches are never dispensed (`BATCH_EXPIRED`); staff dispose of them (`discard_night_stock`). Visit: one `pharmacy` charge per item. Walk-in: one `pharmacy` income row. |
| Close | Worker once the next morning's `close_time` has passed (auto-close on), staff within ±30 min or later, or an admin any time (forced) | Each batch with stock left: expired (`expiry_on < today`) → `discard` movement; otherwise → `return` movement on the same main item (reason `night return: …`). `qty_remaining` ends at zero and the cycle's totals are final. |

Main pharmacy keeps one batch per item (`pharmacy_items.batch_no`/`expiry_on`), so a night batch
comes from that one batch and goes back to the same item; the reason text keeps the night batch
number for traceability.

**Worker.** `night_pharmacy_service::worker::run` runs every 5 minutes on the Tauri runtime from app
setup, so it works with the LAN server off. It never opens in the last hour before closing, never
reopens a night that already ran (an admin's early close stays closed), and notifies pharmacy users
(admins when there are none) about restock warnings and main stock below night par for tonight.
The page shows a failed auto-open from 5 minutes after `open_time`, and an overdue close.

**Discrepancy.** Per cycle and item: received − dispensed − discarded (from movements) − returned −
on hand (from the batch rows). It is zero in normal operation; stock that leaves a batch without a
movement shows as a gap. It appears in cycle history, Reports → Night pharmacy, and the night
pharmacy PDF (`generate_night_pharmacy_report`, one day or a month).

**Totals** are valued at the night item's sale price, so restocked = dispensed + returned +
discarded for a clean cycle. Night timestamps are local time.

## Walk-in lab receipt

A desk walk-in for lab tests only (`walkin_lab_service`, migration 046). One Immediate transaction:
patient (desk registration rules) → visit (`visit_type = 'walkin_lab'`, no doctor, no token) → lab
order and its `lab` charges → counter payment spread oldest charge first via `payment_service::record_in`
→ reporting time stamped on `lab_orders.report_due_at` (host local `YYYY-MM-DD HH:MM:SS`). Overpaying
rolls everything back. `visit_type` values are held by triggers (`opd|ipd|walkin_lab|emergency`),
because the column predates CHECK support via `ALTER TABLE`.

**Reporting time.**

```
for each test on the visit's live lab orders:
    hours = lab_tests.turnaround_hours                      (if set, > 0)
         ?? settings lab.turnaround.{category}_hours        (hematology, biochemistry, serology,
                                                             microbiology, pathology, urine)
         ?? settings lab.turnaround.default_hours           (24)
slowest  = max(hours)            -- no tests ⇒ default_hours
minutes  = ceil(slowest × 60 × (100 + buffer_percent) / 100)   -- buffer default 10
due      = round_up_to_15_min(paid_at + minutes)
```

Example: CBC (hematology 2 h) + FBS + HbA1c (biochemistry 4 h), paid 14:22 → 4 h × 1.1 = 4 h 24 m →
18:46 → **19:00**, printed "Today, 7:00 PM". The stamped value is reused on every reprint.

**Printing.**

```
receipt::model ──┬─ build()  → 80mm PDF ── desktop: prints/ + opener · LAN/phone: GET /api/walkin-lab/{id}/receipt-pdf
                 └─ escpos() → ESC/POS  ── desktop: token-slip thermal printer (print_walkin_lab_receipt)
                                           LAN:     GET /api/thermal/walkin-lab/{id} (raw ESC/POS, DESK_ROLES)
```

**Lab phone walk-ins: register on the phone, reception collects.** The lab role holds no money and opens
no shift, so the phone (`features/lab_walkin/`) calls the money-free `create_lab_intake`. Every lab intake
is a `walkin_lab` visit (no doctor, no token) with `report_due_at` computed at registration, and it
raises the reception billing handoff. Reception opens the visit from the inbox, collects, and prints the
80mm receipt from the visit page. The receipt carries prices, so the phone never prints it; Bluetooth
printing from a lab phone is not built.

```
lab phone ── create_lab_intake ──▶ walkin_lab visit + order + report_due_at + billing_handoff
                                     │ (reply: ids + reportingTime, no prices)
reception inbox "Open for billing" ──▶ /visits/{id}: Collect Payment ─▶ Print walk-in receipt (80mm)
```

## Adding a domain

1. Create `src/features/<domain>/{components,hooks,api,schemas}` plus a `<Domain>Page.tsx`.
2. Define Zod schemas first and export `z.infer<>` types.
3. Add `<domain>Api.ts` using `apiCall()`; do not call `invoke` or `fetch` directly.
4. Add query/mutation hooks with a dedicated query-key object.
5. Build a `columns.tsx` and a thin wrapper around `<DataTable />`.
6. On Rust: add a model, repository, service, and command module; register commands in `src-tauri/src/lib.rs`.
7. Add the command arm in `src-tauri/src/server/dispatch.rs` and its capability group in `src-tauri/src/auth.rs`; unknown commands must not become implicitly open.
8. Add the route in `src/app/router.tsx`, a page in `src/shared/components/shell/appRegistry.ts` (and `src/app/layouts/sidebar-nav.ts` for phones), and a `rolesForPath` entry if it needs gating.

Until a domain is implemented, its page renders the shared `<EmptyState />` with “Coming soon”.

## LAN trust

**LAN-only enforcement.** `services/lan_guard.rs` allows a client only when it is loopback (the desktop app) or in the same /24 as the host's LAN IPv4 address: `settings.lan_override_ip` when set (private IPv4 only, editable in Settings → Server & LAN, applied on the next request), otherwise the addresses found with a no-traffic UDP route probe (cached 30s). With neither, or an invalid stored override, it fails closed to loopback only. Axum applies it as the `lan_only` layer to every `/api` route except the public `/auth/status` probe and `/queue/display`; a refusal is `403 LAN_ONLY`. Tauri commands check the address stored in `sessions.last_client_ip` at session creation (loopback for IPC). Devices on a different subnet (for example Wi-Fi on `192.168.2.x` with the host on `192.168.1.x`) are refused by design.

**Attendance and shift-close OTPs.** Staff check in from the top bar (`check_in`, free) and check out with a 6-digit code (`check_out`). Reception or admin issues codes on `/attendance` (`create_shift_close_otp`); a code lasts 5 minutes, issuing a new one expires the previous one, it is single-use (atomic `UPDATE … WHERE used_at IS NULL AND expires_at > now`), 5 wrong guesses burn it. Issuers are admin (anyone, including themselves) or a reception-profile user for anyone except themselves — so one receptionist releases another at handover; other profiles get `FORBIDDEN` even if a custom role grants them `desk` (`otp_service::ensure_may_issue`). Admins see an attendance history on the same page (`list_attendance`, date range, CSV export). Non-admin `close_shift` must include `otpCode`; the code is spent in the close transaction and also checks the closer out. Admin closes without a code.

**Duty rosters.** `duty_rosters` (migration `024_roster.sql`, version 28) holds one shift per staff member per day (`morning`/`evening`/`night`/`off`). Saves notify the staff member's linked login (`users.staff_id`) at 08:00 local the day before the shift, or at once if that time has passed; a bulk call writing more than 10 rows sends one message per person. Repeats within 10 minutes rewrite the pending row (`enqueue_or_merge`). A 15-minute task enqueues a "shift starts in N minutes" reminder for shifts starting 20–35 minutes ahead and stamps `reminder_sent_at` (cleared when the shift type or start time changes). REST aliases: `GET/POST /api/roster`, `POST /api/roster/bulk`, `DELETE /api/roster/{id}`, `GET /api/roster/me`, all through `dispatch::call`.

**SSE token in the URL.** `GET /api/events` accepts `?token=` because `EventSource` cannot send headers, so the bearer token can appear in proxy or access logs. That is acceptable while the server is LAN-only; revisit (short-lived stream tickets or cookie auth) before exposing it to any shared network.

The embedded server binds `0.0.0.0:{port}` (`3777` by default), so the SPA and API are reachable from any device on the same LAN.

**Deployment contract.** One machine (normally the owner laptop) is the host and keeps `server.enabled = true`. It alone owns the authoritative `bismi.db`. Reception and lab desktops open **LAN connection** in the app and store `https://bismi.local:3777` in `client.json`; with that value set, `apiCall()` uses HTTP(S) instead of Tauri IPC and `restorePersistedSession()` skips the local session slot. Phone browsers open `https://bismi.local:3777/login` and use same-origin relative `/api` calls automatically. All clients therefore share the host's users, sessions, catalogs, and records; no replication or conflict resolution is needed.

`db::open()` enables WAL, `synchronous = NORMAL`, and a 15-second busy timeout so readers and writers from several devices can coexist; session heartbeats are throttled to once a minute. TanStack Query refetches on window focus/reconnect, and queue, lab, visit, dashboard, and shift screens poll on short intervals. Backup/restore remains host-only because it replaces the live database file.

**Trust boundary.** `/api` uses permissive CORS for same-LAN clients, so port `3777` must never be forwarded to the internet. With the certificate pair installed, bearer tokens and payloads are encrypted, and the trusted CA makes `https://bismi.local:3777` a secure context, which is what lets the service worker register and the PWA install on phones. Without the pair the server still starts on plain HTTP for setup; browsers then refuse service-worker registration on a LAN IP.

### LAN HTTPS and `bismi.local`

Run these once on the host (PowerShell in the project folder):

```powershell
.\scripts\generate-lan-cert.ps1
node scripts\advertise-bismi-local.mjs
```

The first command creates a private CA (`ca.crt`, `ca.key`, `ca.pfx`) and a server certificate in `%APPDATA%\bismi-complex-hospital\tls\`. The server certificate has SANs for `bismi.local`, `localhost`, `127.0.0.1`, and every non-loopback LAN IPv4 address of the host, for the addresses detected when it is generated; rerun the script if the host IP changes. `ca.key` and `ca.pfx` never leave the host; `cert.pem` and `key.pem` are read by the embedded server. Restart the app after generating.

Distribute only `ca.crt` to staff and doctor devices and install it as a trusted root CA (Windows: double-click → Local Machine → Trusted Root Certification Authorities; Android: Security → Encryption & credentials → Install from storage; iOS: open the file → Settings → General → VPN & Device Management → Trust). Then open `https://bismi.local:3777/login`. The mDNS responder answers `bismi.local` A queries on UDP 5353 to devices on the same LAN; it does not publish anything externally. Set `BCH_LAN_IP` if it chooses a virtual adapter instead of the real LAN address. If mDNS is blocked, add `bismi.local <host-ip>` to each device's hosts file or use the router's local DNS — the certificate already includes the IP SAN. Keep `node scripts/advertise-bismi-local.mjs` running (or register it as a startup task) for name resolution.

## Flutter mobile client

Staff phones run a separate Flutter app in `flutter-app/` (setup and status in
`docs/mobile-setup.md`), for doctors and lab staff only. It replaces the earlier Android app;
the Rust backend and the React app are unchanged. It is a **pure LAN client** of the Axum
endpoints the web app already uses:

| Need | Endpoint |
| --- | --- |
| Connection test | `GET /api/auth/status` (public, exactly `{"ok":true}`) |
| Sign in / out | `POST /api/auth/login`, `POST /api/auth/logout` |
| Validate a stored token | `GET /api/auth/session` (`currentUser` is `null` when no longer valid; also `mustChangePassword`) |
| Doctor queue | `GET /api/get_queue_for_date?business_date=…` (a doctor's tokens only; pick the group with their `doctorId`) |
| Business date | `GET /api/get_current_shift`, else today (as `useQueueBusinessDate`) |
| Lab queue | `GET /api/list_lab_orders` |
| Real-time events | `GET /api/events` (SSE, bearer header) |

A rejected bearer token returns 401 with code `SESSION_EXPIRED` or `UNAUTHORIZED`; both mean
sign in again. `INVALID_CREDENTIALS` is also a 401 and must not be treated as an expired session.

Some phone-only code from the earlier app is still in the Rust and React sources: the
`cfg!(mobile)` paths, `pdf_viewer.rs`, `native_notifications.rs`, the
`set_notification_listener` command, `ServerGate` and the `isAndroidApp()` branches.

### Offline strip

The offline strip (`OfflineBanner`, mounted by the pathless root route `app/RootLayout.tsx`, so
it covers login too) appears when the last query or mutation failed with `NETWORK_ERROR`
(global `QueryCache`/`MutationCache` callbacks in `shared/lib/queryClient.ts`), refetches the
active queries every 10s while shown, and clears on the next successful call. The consult
autosave also flushes when the viewport grows back (soft keyboard closed with Back, which fires
no blur) and when the page is hidden.

### Devices: doctors on Chromebooks, staff on phones

Doctors use hospital Chromebooks (≈1280–1536 CSS px wide, 650–760 px tall, keyboard and
trackpad, often a touchscreen); other staff use their own Android phones. Rules for the doctor
side:

- Touch targets: phone-first `h-11 sm:h-9` controls also get `sm:pointer-coarse:h-11`, so a
  touch Chromebook keeps 44px at desktop width (consult bar, follow-up chips, date picker,
  dialog close). The doctor queue table enlarges row actions under `pointer-coarse`.
- Consult shortcuts: Ctrl/⌘+S saves a draft, Ctrl/⌘+Enter completes (`ConsultActionBar`); the
  hint shows only with a fine pointer at `sm`+.
- Handoff alerts are in-app (toast + bell), so a plain-http Chrome tab works. If the tab is
  hidden when a patient is assigned, the toast stays until dismissed and the tab title reads
  "(n) New patient · …" until the doctor returns.
- Both queues default to the **open shift's business date** (`useQueueBusinessDate`), not the
  calendar date: after midnight tokens still go to the open shift's date.
- Check doctor screens at 1366×657 (1366×768 screen) and 1536×730 (1080p at 125%).

### Chromebook access

Chromebooks access the React SPA at `http://<lan-ip>:3777` in Chrome. Doctor role login works.
No installation needed. For offline capability or native window, run `flutter build linux
--release` in `flutter-app/` and distribute the bundle — this is optional and not the primary
path. (The Linux target is not set up yet: `flutter create --platforms=linux .` first. No `.deb`
or AppImage is built.)

### Phone limits

- **No printing.** Phones only view PDFs; reception prints from the desktop. Physical print
  spooling stays on the host's Rust engine.
- **Sessions expire** after 12 idle hours; the app then returns to the login screen.
- **No mDNS discovery.** Staff type the server's LAN IP.

## v1 deferrals

- Appointments and scheduling: deferred. Visits remain walk-in/token based.
- Recurring income: deferred. Misc income and pharmacy walk-in sales are one-off receipts.
- Insurance claims and external messaging (SMS, WhatsApp, email): deferred.
- Inventory outside pharmacy: deferred. Labs are order-only and do not track consumables.
- TODO: payroll is one payment per staff per month. If instalments are ever allowed, the payslip builder and `(staff_id, month)` uniqueness rule must be revisited.

## Styling

Tailwind CSS v4 is CSS-first: tokens and `@theme` live in `src/styles/globals.css`; there is no `tailwind.config.js`. shadcn/ui is configured through `components.json` (new-york, neutral, CSS variables). Dark mode uses the standard `.dark` class on a root element; the app defaults to light.
