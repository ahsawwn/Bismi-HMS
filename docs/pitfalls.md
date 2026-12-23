# Common pitfalls (full list)

The top 15–20 most-likely-to-recur pitfalls live in `CLAUDE.md` itself so every session
sees them without opening this file. This file is the complete list — all pitfalls ever
documented, grouped by area, nothing shortened. If you hit something here that CLAUDE.md
doesn't mention, it's still in force; CLAUDE.md just didn't have room for all of them.

## Architecture / routing

1. **Leaking money to doctor/lab.** Services must redact billing fields for these roles.
   Never add amounts to clinical or lab screens or DTOs.
2. **Floats for money.** `Number(rupees)` must go through `paiseFromRupees` → `Math.round`.
   Never store rupees.
3. **Adding a route without gating it.** Every new path needs a `rolesForPath` entry, a
   `appRegistry.ts` page (plus a `sidebar-nav.ts` item for phones) with the matching roles, and a `require_any` check in the service.
4. **Logic in a handler.** If an Axum handler or Tauri command does more than parse
   args → call service → map result, move the logic into the service.
5. **Skipping Zod.** Every `apiCall` passes a response schema. `z.infer` types only.
6. **Issuing invoice numbers early.** Numbers are assigned once, at visit completion.
   Never on draft, and never re-issued.
7. **Bypassing the shift gate.** No feature may render or mutate cash data when no shift is open.
8. **New migrations out of order.** Append a new version to `migrations.rs`. Never
   edit a shipped migration.
9. **PageContainer controls max width — don't set max-w-* on the page root directly.**
   Settings/forms `narrow`, lists and detail pages `wide`, dashboards `full`. Page padding
   comes from `MainLayout`.
10. **Settings tabs are URL-driven (`/settings/:tab`) — never use `navigate(-1)` inside settings.**
    Tabs are defined in `src/features/settings/settings-tabs.tsx` (slug + rail group); `/settings`
    redirects to `/settings/hospital`. Unsaved-form guarding works through `StickySaveBar`, which
    reports its dirty flag to `SettingsDirtyGuard` (a `useBlocker` "Discard changes?" dialog).
15. **The Flutter app is a separate codebase — Rust backend and React app are unchanged.
    Flutter talks to the same Axum endpoints.** Do not add phone-only routes or fork the SPA for
    it. `isAndroidApp()` branches in React and `pdf_viewer.rs` / `native_notifications.rs` in
    Rust are leftovers of the earlier Android app.
17. **No `#[serde(alias = "snake_case")]` on HTTP inputs.** `dispatch::with_aliases` already sends
    both spellings; an alias makes the field a duplicate and every HTTP call fails.

## Clinical / consult / queue

11. **Doctor consult pre-fills doctor from auth — never re-ask. Follow-up is optional.**
    The doctor comes from the token / `useAuth().user.doctorId`; patient details and reception
    notes are read-only in `ConsultPatientBlock`. `PrescriptionDialog` shows complaints/diagnosis/
    advice/follow-up read-only from the consultation when one exists. Follow-up uses
    `FollowUpField` (unchecked ⇒ `null`); dates use `shared/components/ui/date-picker.tsx`, not
    `<input type="date">`. Form dialogs use `useGuardedClose` (no overlay close, dirty Esc confirm).
30. **Ready to Print derives prescriptions; visits with no labs count as "all labs done".**
    `list_ready_prescriptions` (`print_ready_repo`, last 3 business days) lists visits with a
    prescription, a finished consult (consultation `completed_at`, token `done` or visit
    `completed`), no lab order still `ordered`/`in_progress`, and no live prescription print
    request. Never require a lab order to exist. Reception's "Print Prescription" is a plain
    `request_print` (no approval), which takes the visit off the list. The doctor's "Send Rx"
    still releases one at once, labs pending or not.
53. **`save_consultation` with `complete: true` must close the token regardless of its current
    status (`waiting` or `in_consult` → `done`), never only `in_consult` → `done`.** The Flutter
    doctor app's `TokenCard` opens the consult screen for a *waiting* token directly
    (`onTap: inConsult ? null : open`, `token_card.dart`) — it never requires `call_next` first.
    Gating the token close on `token.status == TokenStatus::InConsult` left those tokens stuck
    `waiting` forever even though the consultation saved as completed (production bug: "doctor
    fills a prescription, patient still shows waiting"). The fix closes from either `waiting` or
    `in_consult`, no-ops on `done`/`skipped`/`cancelled`, and audits `token.closed_without_call`
    when it was forced from `waiting`. Keep the vitals check (`OPD_VITALS_REQUIRED`) running
    *before* `connection.transaction()` opens, so a vitals rejection still leaves the token
    untouched — don't move the token-close step ahead of it.
54. **`reception_service::create` must book a `doctor_fee` visit charge in the same transaction
    as the visit and token — it never did, this is not a 068/069-era regression.** `git log -p
    --all -- reception_service.rs` shows zero history of this: the only "doctor_fee" mentions in
    that file's history were a test fixture's `default_fee_paise: 50_000` on a `Doctor` struct,
    never used to create a charge. `visit_service::create_in`/`visit_repo::create` only ever
    insert the `visits` row. `home_visit_service::schedule` already does this correctly for home
    visits (`add_charge_in` with `category: "doctor_fee"`, inside its own transaction) — that was
    the template copied here for the plain walk-in/legacy-home-visit-toggle path. Fetch the doctor
    (`doctor_repo::find_by_id`) unconditionally, not only inside `if input.home_visit`, and book
    `doctor.default_fee_paise` as the charge **only when it's `> 0`** — never a hardcoded fallback
    fee for a doctor with none configured (that would silently invent a charge the hospital never
    set). This also means every `doctor_fee`-based accrual in `earnings_service` was reading zero
    rows for ordinary consultations until this fix — check doctor earnings look right after it's
    deployed, not just the visit bill.

## Vitals

45. **patient_vitals requires either admission_id or visit_id — never both null.** A CHECK refuses it. Admission
    reads filter by `admission_id`, OPD reads by `visit_id`; the prescription prints only this visit's vitals.
50. **`vitals.opd_required` must seed `false`, never `true`.** Day-1 doctors cannot be blocked on a
    workflow (the nurse's OPD vitals tab) that nobody has been trained on yet. Migration 068 seeds
    it `false`; an admin opts in later from Settings → Doctors → "OPD vitals". Never flip the seed.
51. **`record_opd_vitals`'s capability list is a union, never a replacement.** It was `NURSING_ROLES`
    (nurse, admin); migration 068 widens it to `OPD_VITALS_RECORD_ROLES` = `[Nursing, Consult]` so a
    doctor can record vitals directly too. Removing `Capability::Nursing` from that list would stop
    nurses from recording OPD vitals — always add to the list, never swap it.
52. **The mandatory-OPD-vitals error code is `OPD_VITALS_REQUIRED`, never the existing
    `VITALS_REQUIRED`.** `VITALS_REQUIRED` already means something else: an entirely blank vitals
    *submission* (`nursing_service/vitals.rs`'s `clean_vitals`, "Enter at least one reading"). Reusing
    it for "this OPD consult has no vitals row at all" would make the frontend error handler and any
    test asserting on the message ambiguous about which check failed.

## Shifts / money

7, 25. **Money/inventory actions require active session — use require_active_session() helper.**
    `shift_service::require_active_session(user_id)` / `require_active_session_named(username)`
    returns `SHIFT_PAUSED` or `NO_ACTIVE_SHIFT`. Call it in every new money or stock write; never in
    a read. Never post money to `shift_repo::any_open` (someone else's drawer) — use the actor's shift.
26. **Pause does NOT require OTP — only final close does.** Each close needs a fresh station QR/code
    (or OTP while the fallback is on), also for a second shift the same day. Admins close, pause and resume anyone's shift without one.
33. **Frontend shift gate and backend open_shift validation must use the same state predicates.
    Mismatch = stuck users.** Both go through `shift_service::state_of` / `open_for_user`; the
    gate reads `ShiftContext.state`, never its own guess. Client caches are per user too: never
    render a query answer cached under a previous login (`resetSessionQueries`).
34. **Logout must pause the shift, not leave it dangling.** `pause_after_logout` on every logout
    path (skipped while another sign-in of that user is live); expiry is the worker's
    `session_expired` sweep. A dangling running session also lets the admin cashier fallback post
    money into a drawer nobody is at.
22. **Raast QR requires bank verification — test with bank app before enabling.** Banks differ on
    tag 26 vs 27 and the sub-tags. No bank is contacted: staff record the payment only after seeing
    success on the patient's phone. Never mark Raast paid automatically.

## Notifications

13. **All notification creation goes through `enqueue_and_broadcast`.** Never insert into
    `notification_queue` from a command directly. It writes the row and pushes due rows on the
    `AppState.events` broadcast at once; future `scheduled_for` rows are pushed by the 30s
    worker. SSE clients only receive events whose `is_for(user_id)` matches. (The older
    `doctor_notifications` token-handoff feed is separate and unchanged.)
14. **Roster notifications MUST go through `enqueue_and_broadcast` — never insert into
    `notification_queue` directly.** `roster_service` sends through
    `notification_worker::enqueue_or_merge`, which rewrites an unread row with the same
    user/kind/`payload.mergeKey` from the last 10 minutes and otherwise calls
    `enqueue_and_broadcast`. Staff reach their login through `users.staff_id`; staff with no
    linked active user get roster rows but no notifications. Roster deletes are admin-only.
16. **staff_call uses flutter_callkit_incoming, everything else uses flutter_local_notifications —
    do not mix channels.**
18. **Lab completion and new-order notifications are enqueued in `lab_service` at status
    flip/create, not from a UI action.** Reception hears once per order, only when it is completed,
    every test has a result or a refusal, and at least one has a result. The actor is never
    notified. They run after the commit and only log failures: an error would make the client order
    or complete twice. Completing stays an explicit tap; results are autosaved, so flipping the
    status on the last one would announce half-typed values. Payload keys are snake_case.
31. **Report ready also tells the visit's doctor** (`lab_notifications/doctor.rs`, kind
    `lab_result_ready_for_doctor`, payload `visit_id`, `lab_order_id`, `patient_id`): logins whose
    `users.doctor_id` is the visit's doctor, once per order, never the actor. Lab orders have no
    `requested_by`; the visit's doctor is the orderer. Desktop opens `/visits/{id}` (Labs card),
    Flutter `/doctor/patient/{id}?tab=labs`.

## Lab

18 (again — see Notifications). 19. **Lab report PDF uses Source Sans 3 bundled font, no hospital header (letterhead is
    pre-printed), 55mm top reserve on page 1.** Pages 2+ start at 15mm. This is the pdfme
    `lab_report_a4` template, repeated per test by `shared/lib/labReport`; reception
    prints it since migration 026. The physical letterhead has not been measured yet.
20. **Lab report generation dispatches on settings `pdf.engine.lab_report_a4` (per kind; not the
    legacy global `pdf.engine`). Default 'pdfme'. Rust builder remains as fallback.** Pathologist
    name/PMDC are in `settings.lab.*`; reception reads them through `get_print_preferences`, because
    `list_settings` is admin-only. The visit packet still uses the Rust builder.
21. **For pos-neg tests, reference column shows 'Expected: Negative' — the
    reference_range.text_range field for these tests stores acceptable VALUES, not the expected
    value. Never display raw text_range for pos-neg tests.** Text tests show a blank reference;
    numeric ones their range. The rule is in `referenceOf` (`labs/lib/lab-report-input.ts`, feeds
    the pdfme template) and `report_service/lab_table.rs` (Rust); change both together.
47. **Lab result entry MUST check role at service layer, not just hide UI.** Here that check already
    lives one layer up, at the command/dispatcher boundary (`capabilities_for` in `auth.rs`, run
    before `lab_service` is ever called) rather than inside `lab_service` itself — that is this
    codebase's normal place for a role gate (see pitfall 4), not a gap. Hiding the matching button
    in `LabOrderCard`/`LabOrderDialog` is the other, necessary half: without it a reception or
    doctor user sees live "Enter Result"/"Mark in progress" controls that 403 on submit.
48. **Reception never gets `enter_lab_results` permission, even as an override.** The seeded
    `role_default_permissions` for reception is `view_lab_orders` only; a one-off grant through
    Settings → Permissions would be a user override on top of that, and would actually matter here
    only if `enter_lab_results` were wired to `record_lab_result`'s command check (it is not — that
    command is gated by role/capability alone). If a live install turns out to have granted it
    anyway, list the affected users in Settings → Permissions → Audit before revoking anything.
24. **Cycle must have open status to dispense — check before every dispense action.** Every night
    dispense goes through `dispense::dispensing_cycle` (open cycle, and the night window unless the
    cycle was forced). Do not add a night stock path that skips it.
55. **`lab_tests.is_external` and `lab_tests.visibility` are two different axes — never conflate
    them.** `is_external` (migration 070) is purely informational: a badge ("In-house"/"IDC"), a
    filter chip, and a bulk action (`mark_in_house`/`mark_external`); it never hides a test from
    ordering. `visibility='lab_only'` (migration 047) is a different, narrower, pre-existing
    concept: it hides a test from doctor/reception pickers entirely, so only the lab can order it
    through the WhatsApp referral flow (`referral_service.rs`). The 432-test IDC import
    (`scripts/import-idc-lab-tests.mjs`, source `'idc-fbr-mou-2024'`) defaults every row to
    `visibility='all'` (so it's immediately orderable) + `is_external=1` (so it's badged/filterable
    as external) — reusing `lab_only` as "is_external" would have silently hidden all 432 tests from
    ordering, directly contradicting the point of importing them. The 6 pre-existing `lab_only`
    tests (VITD, VITB12, HBA1C, TSH, T3, T4) were also stamped `is_external=1` for consistency, but
    their `visibility` was left untouched. Also: 3 IDC codes (`LFT`, `RFT`, `TFT`) were deliberately
    excluded from the import because they collide by name/code with the hospital's own
    `lab_profiles` bundles of the same name — a genuinely different thing (IDC's flat-fee package
    vs. the hospital's own bundle of individual tests), left as a manual admin decision rather than
    auto-resolved. See `scripts/data/idc-lab-rate-list-2024.excluded.json` for every excluded row
    and why, and `docs/features.md` "IDC lab catalogue import" for the full picture.

## Permissions / roles

36. **Permissions are additive — never remove require_role() checks. Both role AND permission must
    pass.** Never swap a `require_any` for a permission check; add the permission next to it with
    `auth::require_with` and an entry in `auth::permissions::permission_for` (plus its role defaults).
37. **Admin implicitly has all permissions — never add explicit grants to admin users.** The service
    refuses them (`ADMIN_IMPLICIT`), and the admin role's defaults cannot be revoked.
38. **Changing role defaults is destructive. Always confirm twice in UI.** A role default change hits
    every login of that profile at once; use user overrides for one person.
49. **Critical capabilities (`consult`, `queue`, `prescriber`, `duty`) require typed "REMOVE"
    confirmation in Settings → Roles. Never remove these from a role without admin confirmation.**
    These are `Capability` enum values edited as checkboxes on the **Roles** page
    (`role_permissions` table) — removing one from a role that currently has it blocks a core
    doctor workflow (consult completion, the queue, prescriptions, duty toggling) for every active
    user of that role. `role_service::update` refuses the save with
    `CRITICAL_CAPABILITY_REMOVAL_REQUIRES_CONFIRMATION` unless `UpdateRole.confirmed = true`; the
    SPA's `CriticalCapabilityConfirmDialog` only sets it once the admin types "REMOVE". Every add
    or remove of a capability is logged to `audit_log` as `role.capability.added`/`.removed` with
    JSON `metadata` (`capability`, `roleCode`, `affectedUserCount`, `wasCritical`); Settings →
    Roles' "Recent changes" panel reads the last 20 and can undo only the single most recent one
    (`undo_role_capability_change` reverses it and logs the reversal as a new event — never edits
    or deletes the original row, keeping the log append-only). **`record_payment`, `close_shift`
    and `enter_lab_results` are not `Capability` values** — they are rows in the separate additive
    Permissions layer (`permissions`/`role_default_permissions`, migration 042, Settings →
    Permissions), which already has its own double-confirm and append-only `permission_audit`
    trail; don't try to add them to the Roles page's capability picker.
    A capability-gate 403 now names the missing capability and role (`Capability::forbidden_detail`,
    shared by `session_service.rs` and `server::dispatch.rs`) instead of the old generic "Your role
    does not allow this action"; for a critical capability the SPA and Flutter error toast add a
    "Copy error details" action (role, missing capability, time, user, build) wired at the doctor
    queue's Mark done and the Flutter Complete Consult paths — the one proven real-world site, not
    retrofitted into every mutation's `onError`.

## Patient registration

23. **Patient conflicts (CNIC vs phone different owners) MUST be resolved by reception — never
    auto-merge.** Not even with `allowSharedPhone`. Never create a patient outside
    `patient_service::{create_from_desk, register_in, register_for_lab, import}`;
    `create_or_find` is test-only because it reuses a phone's owner without asking.
43. **Registration must be online — no offline queue for token numbering.** Token numbers come from the server
    so every reception device shares one sequence. A phone that cannot reach the server refuses to register a
    patient or create a visit; never add an offline queue or a client-side token guess.

## Tasks

32. **accept_task MUST be a single UPDATE with WHERE status='open' — never SELECT then UPDATE.**
    Eligibility and expiry live in the same statement (`task_repo::accept`); a lost race is read
    back only to word the error. `task_service/tests.rs` races two threads on one task.

## Attendance

35. **QR token consumption must be atomic UPDATE with WHERE used_at IS NULL AND expires_at > now —
    never SELECT then UPDATE.** `qr_attendance_repo::consume` spends it inside the action's
    transaction; a failed action rolls the spend back. Never keep a token past its 60s TTL, and
    always announce `attendance_qr_used` after commit so the station shows a fresh code.
42. **QR scanner needs explicit permission request before controller.start() — silent failures show as
    infinite spinner.** Keep `autoStart: false` and `startCamera` (permission, then start, with a timeout); never
    re-request the permission on app resume (closing the dialog resumes the app), only re-check its status.

## PDF / printing

39. **Credit is injected at render time — do not add credit fields to individual template JSON files.**
    pdfme: `withDeveloperCredit` after layout; Rust: `PdfReport::set_credit` / `ThermalDoc::with_credit`.
    The text comes only from `branding_service::format_credit` (the Settings preview mirrors it).
40. **Cross-match, transfusion, blood issue slip, and safety checklist deliberately exclude the credit —
    keep them clean for legal/clinical review.** `branding_service::EXCLUDED_KINDS`; their Rust builders
    call `set_credit(None)` or never add it.

## Blood bank / gynec

28. **Blood compatibility matrix is a hard safety requirement — any change needs unit tests passing.**
    `compat_tests.rs` covers every recipient × donor × component. Never check compatibility only in the UI.
29. **Pregnancy-unsafe drug warnings are advisory, not blocking — doctors can override, but the
    prescription PDF prints the warning.** Never make `check_drug*` refuse a prescription, and keep
    `drugs.rs` the only place a category becomes a severity.

## Earnings

44. **Share accrues on charge creation date, not payment date. Doctors see earnings the day they saw the patient.**
    Dated by the visit's shift business date; voided charges and cancelled visits never accrue. Never price a past day
    with today's rate — read `share_rates` for that day.

## Seed / setup

41. **The Bismi seed refuses to run if any users/doctors/wards exist.** (`SEED_REFUSED`: also any
    staff, or a second user.) To re-seed, delete the database file and reinstall, or add records
    manually in Settings. The data lives only in `seed_service/data.rs`; tests use `test_data_*` names.

## Desktop

46. **If minimize_to_tray is ON, window close does NOT quit the app — server keeps running. This is
    intentional for hospital use.** Only tray → Quit Bismi exits. Keep the tray icon and the
    `CloseRequested` handler together: hiding without a tray leaves no way back.

## Frontend dialogs

27. **Every dialog uses DialogHeader/Body/Footer. Default width max-w-2xl. Forms use useDirtyGuard.**
    `DialogContent` is a column: header and footer stay put, only `DialogBody` scrolls; a direct
    `<form>` child gets the same layout (`<form><DialogBody/><DialogFooter/></form>`). Width via
    `size`: `confirm` (md) · `sm` (lg, small forms) · default `form` (2xl) · `complex` (4xl) ·
    `wizard` (6xl) — not `sm:max-w-*` classes. Outside clicks never close a dialog holding a form;
    `preventClose` blocks Esc/✕ while submitting. Footer = [Cancel] (outline) + one primary or
    destructive action (`AlertDialogAction variant="destructive"` for Delete/Deactivate/Reject).
    Form bodies start with `<FormErrorBanner mutation={…} />`; field errors use `FormMessage` /
    `FieldError` and required labels `FormLabel required` (red dot, no `*`), all from
    `shared/components/ui/form.tsx`. Toasts: success 2s, error 5s (set once in `sonner.tsx`),
    bottom-right on desktop, top-center on phones. Dialog motion is CSS keyframes in
    `globals.css` (`animate-dialog-*`); there is no tw-animate-css, so `animate-in` classes do nothing.

## LAN / networking

12. **LAN override in `settings.lan_override_ip` takes precedence over auto-detect.**
    `lan_guard` admits the /24 of the override when set (private IPv4 only), else the detected
    address, else loopback only (fail closed; an invalid stored override also fails closed).
    Saving it applies on the next request. Public `GET /api/auth/status` returns exactly
    `{"ok":true}` — never add fields; session status is LAN-only `GET /api/auth/session`.

## 80mm slips

58. **80mm slips wrap long text; they never cut it.** Raw ESC/POS goes through `EscPos::line`, `row` and
    `paragraph` (`escpos_text.rs`: wrapping, ASCII replacements for `·`/`—`/accents, ISO dates); the PDF
    twin goes through `ThermalDoc`. Don't truncate names, amounts or addresses in a slip builder.
    Database stamps are UTC: print them with `token_slip::display_time` / `display_day`, never by slicing
    the string. `Get-Printer` status is read by name, not by number, and has no `Default` column.
    To see every slip without paper, run `reports/thermal_samples.rs` on a **copy** of a database.
