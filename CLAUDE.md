# CLAUDE.md — Bismi Complex Hospital

## What this is

A desktop hospital-management app for Bismi Complex Hospital (Pakistan). It covers the
front desk (patients, visits, token queue), clinical work (doctor desk, consultations,
prescriptions, IPD wards/beds), the lab, pharmacy stock, and finance (invoices, income,
expenses, payroll, daily day-book, reports).

It is one Tauri v2 app with an embedded Axum server on `0.0.0.0:3777`, so other machines
on the LAN (phones, reception PCs) can use the same React SPA over HTTP. Data lives in
SQLite at `%APPDATA%/bismi-complex-hospital/bismi.db`.

## Quick start

```bash
pnpm install
pnpm tauri dev                     # desktop app + embedded LAN server
pnpm tsc --noEmit                  # type-check the frontend
(cd src-tauri && cargo check)      # type-check the backend
pnpm build                         # tsc + vite build into dist/ (embedded in the binary for Axum)
```

The first run shows `SetupPage`, which creates the admin account. After that, `LoginPage`.

## Flutter mobile app

Staff phones (doctor, lab, nurse, cleaner, reception; admin read-only) use the Flutter app in `flutter-app/`; setup is in
`docs/mobile-setup.md`. Feature-first like the SPA: `lib/features/<domain>`, `lib/shared`,
`lib/app` (router, providers). UI imports `package:material_ui/material_ui.dart`.

```bash
cd flutter-app && flutter build apk   # build
cd flutter-app && flutter run         # dev, on a connected phone
cd flutter-app && flutter test        # tests (and `flutter analyze`)
```

Flutter theme matches desktop: teal primary, 12/8/6 radius, system fonts, tabular money.
Source Sans stays on PDFs. Rules, tokens and samples: `docs/mobile-design-system.md`.

- **Tokens.** Colours are the sRGB of the `globals.css` oklch tokens (`shared/theme/app_theme.dart`,
  `StatusTone` for bright dots/borders); `AppSpace`, `AppText`, `AppMotion` in `tokens.dart`.
  Component themes (`theme_components.dart`) keep Material 3 on but drop its tint, scrolled-under
  shift and sparkle ripple, and build text styles from `bodyMedium` so they keep the font family.
- **Shared pieces.** `AppCard` (tappable: 0.98 press + light haptic, no ripple), `SectionHeader`,
  `CountPill`, `AppBottomNav` (custom; each `NavDestination` names an outlined and a filled icon),
  `AsyncList` (skeleton → rows/empty/`ErrorCard` + Retry, optional `header`), shimmer `SkeletonList`,
  `EmptyState`, `CompactDialog` (320dp; `confirm(destructive: true)` = red + medium haptic),
  `StickyActionBar` (scroll content pads 80), top bar `ConnectionDot` + `ProfileAvatar`.
- **Motion.** Pages fade + slide 200ms (`page_transition.dart`); no bounce. Status bar icons follow
  the theme (`overlayStyle`), also on pages without an app bar.
- The nurse Patients tab badge counts overdue vitals (`needsVitalsCountProvider`).

## Flutter doctor workflow

Flutter doctor workflow complete — mirrors React DoctorQueuePage + consult.

- **Same endpoints as React.** Text saves as a server draft (2s after leaving a field); medicines,
  lab tests and the IV order stay in an encrypted on-phone draft until Complete Consult.
- **Complete is several calls** in order: draft, prescription, labs, IV, then `complete: true`
  (which closes the token). Lab and IV attempts are stored before sending, so a retry after a lost
  reply checks the server instead of ordering twice. Keep that when adding a step.
- **No prices:** the server redacts them for doctors, so lab selection shows a test count.
- **No drug catalogue on the server:** medicine names are suggested from the patient's earlier
  prescriptions. **No token SSE event:** the queue polls every 10s and on any SSE event.
- IV additives go into `medicineName`; there are no separate fields for them.

## Flutter notifications

Code: `flutter-app/lib/features/notifications/`.

- **Service.** `listener_service.dart` is a `flutter_background_service` foreground service
  ("Bismi Hospital — listening") in its own isolate. It reads the token from secure storage and
  `server_url` from shared preferences, holds `GET /api/events?token=` open (`event_listener.dart`:
  backoff 1s→60s) and is started/stopped by `alerts_controller.dart` on sign-in/logout. A rejected
  session shows a "Signed out" notification and stops it. The SSE event has no `payload`; caller
  and message come from `title`/`body`.
- **Catch-up.** On every `ready`/`resync` it reads `GET /api/notifications` and delivers unread
  rows above the last seen id. Missed urgent calls ring only if under 2 minutes old.
- **Push wake.** `push_wake.dart` (`firebase_messaging`). The phone registers its token with
  `POST /api/push/register` on sign-in and resume. For each staff call the server pushes only a
  notification id; the push makes the listener reconnect, and catch-up rings that call. Ringing
  stays in the listener, so a call that also arrives over SSE rings once. Needs
  `flutter-app/android/app/google-services.json` (git-ignored; Firebase Android app
  `com.bismicomplex.bismi_staff`), `fcm-key.json` beside the database, and internet on the server
  and the phone. Without the file push is simply off.
- **Type `specialUse`, not `dataSync`:** Android 15 forbids starting `dataSync` at boot and stops
  it after 6 hours a day. Boot restart is the plugin's own `BootReceiver`; no custom receiver.
- **Call UI.** Only `staff_call_urgent` and `task_urgent` ring (`NotificationEvent.rings`,
  `notification_event.dart`). A plain `staff_call` (urgent toggle off in the call sheet) is, by
  design, an ordinary `flutter_local_notifications` push on `bismi_general` — no ring, no
  full-screen, same as roster/lab/print/task/chat notifications. This is intentional (since
  `bffa2cf`), not a regression: before that commit every call rang, and some staff still expect
  that. If a call "stopped ringing," check first whether it was sent urgent — the fix is to use
  the urgent/emergency call option, not a code change. `staff_call.dart` →
  `flutter_callkit_incoming`: 30s ring (`res/raw/staff_call.ogg`), Acknowledge → `POST
  /api/notifications/{id}/read`; Dismiss and timeout leave it unread. The call is shown twice on
  purpose: first the ringing notification, then (with "display over other
  apps") `isFullScreen`, which only opens the screen and never rings by itself.
- **No Telecom.** The manifest removes `MANAGE_OWN_CALLS`. With it the plugin registers a call
  shown twice as two phone calls and one keeps ringing in Android's phone system. Keep it removed.
- **Channels.** `bismi_general` (updates), `bismi_service` (the persistent notification),
  `bismi_calls` (created, but callkit posts on its own hard-coded channel of the same name).
- **Permissions.** Notifications are asked at launch, the battery exemption once, and
  `PermissionBanner` stays up while notifications, full-screen intents or overlay are off. Without
  overlay, a phone in use gets a heads-up whose Answer/Decline labels belong to Android.
- **Android limits.** Force-stop: nothing arrives until the app is opened. Silent mode: no sound,
  but screen and vibration (sent as an alarm, since callkit skips it). DND: may mute sound, and
  its settings decide about vibration and the screen. Sessions last 12h, then calls stop.
- **XOS (Infinix/Tecno) freezes the service anyway** — see `docs/mobile-setup.md`. Do not rely on
  SSE alone for calls on those phones; push wake is what reaches them.

## Flutter lab, attendance and notification center

Flutter mobile app feature-complete for doctor, lab, and staff tools. Admin phones are
read-only; reception phones register patients and create visits (see Mobile admin + reception). Payments
and printing remain desktop-only.

- **Result entry** (`features/lab/`). A result is autosaved 1s after its field is left (hiding the
  keyboard counts) through `ResultDrafts`; failed saves stay on screen with Retry. The server
  replaces `resultNotes` on every save, so the stored notes are sent back. A recorded result can
  no longer be refused, so autosave is held while the refuse dialog is open.
- **Done** means a non-blank value or a refusal, not `completedAt` (stamped even when a result is
  cleared). Complete re-reads the order first: the server would reopen a cancelled one.
- **Doctor and token** (`doctorName`, `tokenLabel`, null without one or when cancelled) come on lab
  orders and print requests; age and gender do not. External lab dispatches: see Sample tubes
  + external lab.
- **Reports.** The phone does not print or open reports. "Send to reception" is `request_print`,
  approved in Approvals. `shared/report_cache.dart` only clears, on logout, a report an earlier
  version left in the cache.
- **`completedAt` is server local time**; `orderedAt` and the other stamps are UTC.
- **Staff calls never open a visit:** the payload has only a token label, and labels restart for
  each doctor.
- Polling goes through `pollWhileVisible` (stops while the app is hidden); SSE refreshes
  notifications at once. Mark-all-read is one POST per row.

## Lab mobile parity

Lab has full mobile parity — tests, profiles, blood (partial), and the external lab dispatch (send tubes,
mark received; no money). Tube collection by barcode is desk/desktop only.

- **Shell:** Queue (top tabs Pending · Completed · Blood, `lab_bench_screen.dart`) · Tests · Approvals · Tasks ·
  Chat · Alerts. Completed moved into Queue so Tests fits without dropping Tasks/Chat/Alerts.
- **Tests** (`features/lab/tests/`): every test (search, category chips, Inactive filter) and profiles; full-screen
  create/edit on the desktop's commands (`create/update_lab_test`, `create/update_lab_profile`). Formula only for
  calculated numeric tests, `{{CODE}}` chips; ranges in a bottom sheet (ages typed in years, stored in months);
  code and result type disabled once a test has results. **No prices:** lab reads have none and the phone sends
  `pricePaise: 0`, which the server ignores for lab (keeps the stored price). Bundle pricing stays an admin job.
- **Blood** (`features/lab/blood/`): available stock by group, open requests, match (the server's per-unit verdict;
  incompatible can't be ticked), verify (hidden for the user who matched), issue. Receive/discard/return and the
  issue slip stay on the desktop.

## Doctor patient lookup and urgent calls

Doctor has patient lookup tab. Urgent calls ring phones.

- **Patients tab** (`flutter-app/lib/features/patients/`, doctor only): search by CNIC/phone/name
  (`lookup_patients`, debounced 300ms, results cached 60s); a blank query lists the last 10
  patients this doctor consulted. The record page (`get_patient_lookup` + `get_patient_history`,
  `list_patient_prescriptions`, `list_patient_lab_orders`, `list_patient_iv_recordings`) is
  read-only, shows allergies in red, and shows prescriptions and lab results as in-app sheets:
  the phone still never downloads a PDF. Server: `services/patient_lookup_service.rs`.
- **Doctors read every patient** while `clinical.doctors_see_all_patients` is on (default; Settings →
  Doctors). Reads use `doctor_scope::read_scope`; writes keep `ensure_visit_access`.
- **Calls.** `call_staff` takes `urgent`; `call_role` sends to `reception`, `lab` or `all` (there is
  no nurse role). Urgent rows use kind `staff_call_urgent` (title `URGENT: … needs help`): the
  phone rings CallKit and push wake fires. The desktop `CallStaffDialog` (`features/notifications/`)
  has its own Urgent checkbox (default off, destructive-styled Send button when checked) so desk
  roles can send either kind too — not only Flutter's call sheet. A plain `staff_call` is now an ordinary notification on
  the phone, no ring. A role call shares one `payload.callId` and counts once against 3 calls/min.
  Code: `services/notification_center_service/calls.rs`.
- **Call sheet** (`features/call_staff/`): FAB on the queue (names the token in consult) and on
  patient pages ("About patient …"); presets Reception, Lab, Emergency (= `all`, urgent) or one
  person; the last 5 calls per login are kept in shared preferences for one-tap re-send. The record
  page adds "Call Dr …" when today's open visit is with another doctor. FABs use `heroTag: null`
  (tabs stay alive side by side).

## Nurse role

Nurse role: phone-only, ward-scoped, vitals + notes + IV status. Migration 034 (v38).

- **Profile `nurse`, capability `nursing`** (`roles`/`role_permissions` were rebuilt for their CHECK
  lists). Ceiling = authenticated + nursing: no money, desk, clinical-wide reads, prescriptions,
  labs or pharmacy. Admin has `nursing` too. The SPA shows nurses only `PhoneOnlyNotice`.
- **Ward scope.** `users.staff_id` → `staff.assigned_ward_id` (nurse staff only, active ward).
  `nursing_service::scope` checks every nurse read and write against the admission's bed ward
  (`FORBIDDEN`, 403); no ward ⇒ `NO_WARD_ASSIGNED` (403, fail closed). A nurse login cannot be
  created or saved without that staff link (`STAFF_LINK_REQUIRED`, `WARD_ASSIGNMENT_REQUIRED`).
- **One stay = a run of admissions.** A bed transfer closes the row as `transferred` and opens a new
  one, so vitals and notes are read across the run (`scope::stay_ids`) and written to the current row.
- **Tables.** `patient_vitals` (all readings optional, ≥1 required, physical bounds refused,
  clinical bounds only flagged — `vitals.rs` / Flutter `vitals_rules.dart`), `admission_notes`
  (append-only, triggers refuse UPDATE/DELETE), `iv_recordings.status`
  (`ordered → running → completed`, compare-and-set; nurses never set `cancelled`). Stamps are UTC.
- **Commands** (`commands/nursing.rs`, same services over HTTP): `NURSING_ROLES` for
  `list_nurse_wards`, `list_ward_beds`, `list_ward_admissions`, `record_vitals`,
  `list_active_iv_orders`, `get_admission_orders` (IVs + prescriptions + pending lab test names,
  no prices), `update_iv_status`; `NURSING_READ_ROLES` (+ clinical read, for the desktop) for
  `get_admission_detail`, `list_vitals` (newest first, default 20), `list_admission_notes`;
  `add_admission_note` = nurse or doctor. Calls are `CALL_ROLES` (consult or nursing);
  `call_role` also takes `nurse` and `doctor`. "Call Doctor" is an urgent `call_staff` to
  `doctorUserId` (the active login linked to the admitting doctor).
- **Desktop** reads only: IPD admissions row → `AdmissionNursingDialog` (Vitals timeline, chart
  past 5 entries; Nursing notes), also from visit detail (`VisitNursingCard`). The IV card shows
  "Ward: 1 running · 2 completed".
- **Flutter** `features/ward/`: Beds / Patients / Notifications / Profile; admission page tabs
  Vitals (Record Vitals FAB), Orders, Notes, Overview. Last-vitals badge amber 2–4 h, red > 4 h
  or never. Ward lists poll every 30s while visible.
- Not built (v2): medication administration record, shift handover notes.

## Blood bank

Blood bank: compatibility enforced at service layer, second verification for cross-match, expired units blocked at start_transfusion. NEVER bypass. Migration 035 (v39).

- **No donors.** Units come from external banks (Aga Khan, Indus, Hussaini…) or private donors and are
  received by bag number (`receive_blood_units`). Expiry defaults to collection + shelf life (whole 35 d,
  PRBC 42, platelets 5, FFP/cryo 365); a label date may be earlier, never later. Cost is money: `None`
  for roles without finance.
- **Matrix** (`bloodbank_service/compat.rs`): red cells strict ABO/Rh; FFP reverse ABO, no Rh (O takes any
  plasma, AB plasma is universal); platelets/cryo unrestricted. `compat_tests.rs` checks all 8 × 8 × 5
  combinations against truth tables and an independent antigen model.
- **Flow.** request (`pending`) → `match_blood_units` (all-or-nothing, per-bag refusal text, also stores
  the lab's group when the patient record has none; a group conflicting with the record is refused) →
  `verify_crossmatch` (a different lab user; DB CHECK too) → `issue_blood_units` → nurse/doctor
  `start_transfusion` (unit must be `issued`, unexpired, matrix and patient group re-checked) →
  `end_transfusion`. Request status is re-derived from its units (`requests::refresh_status`).
- **Never edited.** Triggers refuse changes to a cross-match result and deletes of cross-matches and
  transfusions. Cancel releases cross-matched units to stock; issued units are discarded, never restocked.
- **Reactions** ring the visit's doctor (`staff_call_urgent`, push wake) and, with
  `bloodbank.require_reaction_review`, wait for admin review (`transfusion_reaction` notification).
- **Worker** `bloodbank_service::worker` (hourly, from app setup) marks shelf units expired and releases
  their cross-matches.
- **Roles:** page reads `BLOODBANK_ROLES` (lab, desk); bench writes `LAB_ROLES`; requests
  `BLOOD_REQUEST_ROLES` (prescriber, desk); cancel `BLOOD_CANCEL_ROLES`; visit/patient reads
  `BLOOD_VISIT_READ_ROLES` (nurses ward-scoped); start/end `TRANSFUSION_ROLES` (nursing, consult);
  reaction review admin.
- **Paper:** Cross Match Report and Transfusion Record (A4, printpdf), Blood Issue Slip (80mm PDF +
  ESC/POS to the token-slip printer). No prices.
- UI: `/blood-bank/:tab?` (dashboard, requests, inventory, transfusions, reactions), `VisitBloodCard`,
  patient "Blood" tab, Settings → Blood Bank; Flutter nurse admission "Blood" tab.

## Operation theatre

OT: three-phase WHO safety checklist required for start/complete. Signed surgeries are locked.
Migration 036 (v40).

- **Tables.** `ot_rooms`, `surgeries` (cancelled, never deleted — trigger), `surgical_checklists`
  (a completed phase is locked by trigger), `surgery_consumables` (implants need a lot number),
  `post_op_rounds` (append-only), `surgery_blood_requests`, `surgery_consent_scans` (image BLOB).
  The migration rebuilds `visit_charges` to add categories `surgery`, `ot_charges`, `anesthesia`
  (frontend `chargeCategorySchema` and report labels know them).
- **Gates (`ot_service`, never only in the UI).** Start needs sign-in + time-out while
  `ot.safety_checklist_required` is on; Complete always needs sign-out and a "procedure performed".
  Phases complete in order; sign-in moves the surgery to `pre_op`. An emergency override completes a
  phase without every tick: doctors/admin only, reason required, audited `ot.checklist.override`.
- **Booking.** Open visit with a registered patient; active doctors; scrub/circulating nurse = active
  staff `nurse`; the patient's current admission is linked (else day-care). No overlap in one room,
  across midnight too (`OT_ROOM_BUSY`). Anesthesia without anesthetist is a warning, and no
  anesthesia charge is booked.
- **Money.** Only the desk prices (charges, consumables); doctors/nurses get `null` money fields.
  Charges are visit charges linked by id. Cancel voids unpaid ones and keeps paid ones for a
  payment reversal; postpone keeps them. Linked blood requests are cancelled on cancel.
  Blood units at booking raise a request while `bloodbank.crossmatch_for_surgery` is on.
- **Signature.** Only the primary surgeon signs a completed record; then every edit is refused
  (`SURGERY_SIGNED`) until the surgeon or an admin reopens it with a reason (audited). Post-op
  rounds continue after signing.
- **Scope.** Doctors on the surgery's team or owning the visit write; nurses reach a surgery as its
  OT nurse or through the admission's ward. Completion notifies the ward/OT nurses
  (`surgery_completed`, payload `admissionId`).
- **Roles:** `OT_READ_ROLES`, `OT_SCHEDULE_ROLES` (consult, desk), `OT_SURGEON_ROLES` (consult),
  `OT_CHECKLIST_ROLES` (consult, nursing), `OT_ROUND_ROLES` (nursing); rooms admin-only.
- **Paper (printpdf):** Operative Notes and Surgical Safety Checklist (A4, no prices), OT Booking
  Slip (80mm PDF + ESC/POS, report/NPO times from `ot.report_hours_before` / `ot.npo_hours`).
- UI: `/ot/:tab?` (Today, Week schedule with drag-to-reschedule, OT rooms), `/ot/surgery/:id`,
  visit `VisitSurgeryCard`, Settings → OT; Flutter nurse admission "Surgery" tab (shown when the
  stay has one) with elapsed timer and the post-op round sheet.

## Gynec / OB workflow

Gynec/OB workflow gated by doctor specialty. Pregnancy records link to visits via ANC. US reports
signed + locked. Migration 037 (v41).

- **Gate.** No new role: `gynec_service::access::is_gynec_specialty` matches "gyn"/"obst" in
  `doctors.specialty` or the new `doctors.specialty_detail` (Settings → Doctors). Writes need
  `GYNEC_WRITE_ROLES` (consult) **and** a gynec doctor (admin passes) → `GYNEC_SPECIALTY_REQUIRED`
  (403). `get_gynec_context(visitId).enabled` decides whether the consult shows "Obstetric / Gynec"
  (desktop between examination and diagnosis; Flutter the same). A consult never needs a pregnancy.
- **Pregnancies.** EDD = LMP + 280 (`dates.rs`); a scan EDD (`edd_by_scan`, also set when the first
  obstetric dating scan is signed) wins for gestation. One active per patient (partial unique
  index); never deleted (trigger) — `record_delivery` closes as `delivered`, `close_pregnancy` as
  `miscarried|terminated|transferred`. `anc_visits` is one row per pregnancy per visit (upsert,
  gestation stamped at save).
- **Ultrasound.** Draft → `sign_ultrasound_report` (findings + impression required) → trigger
  refuses every edit (`ULTRASOUND_SIGNED`) until `reopen_ultrasound_report` (signer or admin, reason,
  audited). Obstetric scan types need a pregnancy. Images: ≤4 JPG/PNG (sniffed, ≤5 MB) as files in
  `us-images/{patient_id}/` beside the database, relative paths in `image_paths` — never BLOBs.
  Hadlock GA per measurement and the EFW centile (`biometry.rs` ↔ `features/gynec/lib/biometry.ts`)
  are display-only. Paper: Ultrasound Report, A4 printpdf, 55 mm letterhead gap, first 2 images
  (`reports/pdf/image.rs`), `generate_ultrasound_report` / `GET /api/ultrasound-report/{id}`.
- **Drugs.** `common_drugs` (brand, generic, FDA category, `late_pregnancy_category` from 28 weeks,
  note; 67 seeded). Matched by brand prefix or generic word (`drugs.rs`). D/X → contraindicated,
  C → caution, A/B → safe, unmatched → unknown. Consult UI warns gynec doctors per medicine row
  (`check_drugs_pregnancy_safety`); both prescription engines print "Gravida/Para", gestation,
  "Pregnancy cautions", next ANC (= follow-up) and "Ultrasound advised" whenever the patient has an
  active pregnancy (`gynec_service::prescription::for_prescription`).
- **Reads:** `GYNEC_READ_ROLES` (clinical read, nursing — nurses only for patients admitted on their
  ward); `get_admission_pregnancy` feeds the Flutter nurse overview. UI: consult `ObstetricSection`,
  patient "Obstetric" tab (shown with ≥1 record) + pregnancy/high-risk strip, `UltrasoundDialog`,
  `DeliveryDialog` (links a C-section's OT record); OT booking takes `initialProcedure`/`stayOnPage`.
- Not built: pdfme `ultrasound_a4` template (printpdf only), image upload on the phone, a drug
  catalogue editor.

## Staff tasks

Tasks: broadcast to role/group/individual, first-to-accept wins (atomic UPDATE). Cleaner role added.
Migration 038 (v42).

- **Tables.** `staff_tasks` (status `open → assigned → in_progress → completed`, or `cancelled` /
  `expired`), append-only `staff_task_events`, `staff_task_recipients` (who was offered it, so
  "Task taken by …" reaches exactly them), `staff_groups` + `staff_group_members`. Role groups
  (All Nurses/Cleaners/Lab Techs/Receptionists, seeded) have no member rows: members are the active
  users of that role when the task is sent. Stamps are UTC `YYYY-MM-DD HH:MM:SS`.
- **Accept** (`task_repo::accept`) is one UPDATE whose WHERE carries `status = 'open'`, not expired
  and the eligibility rule (`task_repo/lists.rs::ELIGIBLE`: direct user, my role, a role group of my
  role, a custom group I am in, or broadcast — never to admins, never the creator). A loser gets
  `TASK_ALREADY_TAKEN` (409); never eligible `TASK_NOT_YOURS` (403); finished/expired `TASK_NOT_ACTIVE`.
  Start/complete are compare-and-set on the assignee. Cancel: creator or admin, reason required.
  Reassign: admin only; old assignee is told, new one gets it as accepted.
- **Targets.** `role` takes `nurse|cleaner|lab|reception`; `broadcast` = every active non-admin.
  No recipient ⇒ `NO_TASK_RECIPIENTS`. Optional visit and bed links; expiry 1 min–7 days.
- **Notifications** (after commit, failures only logged): offer `task_broadcast`, or `task_urgent`
  for urgent (rings CallKit like `staff_call_urgent`, push wake fires for both offer kinds);
  `task_taken` (taken, cancelled, unassigned); `task_update` to the creator (accepted, completed,
  expired). Worker `task_service::worker` (every minute, from app setup) expires overdue open tasks.
- **Roles:** create + target lists `TASK_CREATE_ROLES` (consult, desk); work/list/cancel `ALL_ROLES`
  (checked in the service); reassign and all-tasks list admin. **Cleaner** profile = `authenticated`
  only: phone-only (`PhoneOnlyNotice` on desktop), no clinical data, no money.
- **UI.** Desktop `/tasks` (admin, reception, doctor; `features/tasks/`): My tasks, All tasks (admin,
  role filter), Create / Cancel / Reassign / detail with history. Flutter `features/tasks/`: Tasks tab
  for doctor, lab, nurse and cleaner (Open for me / My Tasks / Created; Accept, Start, Complete with
  notes; expiry countdown); cleaner shell = Tasks, Notifications, Profile; nurse Beds shows
  "Open tasks (N)" and a bed-linked task opens `/nurse/beds?focus={bedId}`. Reception has no phone
  shell, so its tasks are desktop-only.
- Not built (v2): dependencies/chaining, recurring tasks, SLAs/escalation, group editing UI,
  cleaner ward assignment.

## Chat

Chat: group messages over LAN, SSE real-time, no external delivery. Role groups auto-created.
Migration 039 (v43).

- **Groups are `staff_groups`.** Role groups (All Nurses/Cleaners/Lab Techs/Receptionists from 038,
  All Doctors/All Admins from 039) have no member rows: members are the active logins whose role
  profile matches (`chat_repo::MEMBER`), so a new nurse is in "All Nurses" at once, with no user hook.
  Custom and ward groups use `staff_group_members`. Anyone creates a custom group (and manages it);
  role/ward groups are admin-only. Add/remove: admin or creator (any member may leave); role groups
  refuse it (`CHAT_ROLE_GROUP`).
- **Rules (`chat_service`, every read and write).** Member only (`CHAT_NOT_MEMBER`, 403); edit = sender
  within 15 min (`CHAT_EDIT_WINDOW`), delete = sender within 1 min (`CHAT_DELETE_WINDOW`), soft delete
  (body and quote come back empty, "Message deleted"). Triggers enforce the same windows, freeze
  sender/group/time and refuse hard deletes — never loosen them. Body ≤ 4000 chars; replies only within
  the group. Read marks only move forward; unread = live messages from others after the mark.
- **Real-time.** `AppEvent::ChatMessage` (SSE `chat_message`: groupId, groupName, messageId,
  senderName, bodyPreview) to every member except the sender; `chat_update` on edit/delete. **Never a
  `notification_queue` row**: chat stays out of the bell, push wake and the call ringer.
- **Commands** (all `ALL_ROLES`): `list_chat_groups`, `list_chat_messages` (50, `beforeId` = older),
  `send_chat_message`, `edit_chat_message`, `delete_chat_message`, `mark_chat_read`,
  `chat_unread_counts`, `list_chat_members`, `list_chat_users`, `create_chat_group`,
  `add_chat_member`, `remove_chat_member`. `message_attachments` exists but is unused (v2).
- **Desktop** `/chat?group=` (`features/chat/`): rail + thread, runs per sender within 5 min, day
  separators, hover actions, Enter sends; sidebar badge = total unread. SSE chat events refetch chat and
  toast "Group · Sender" unless that thread is open.
- **Flutter** `features/chat/`: Chat tab for doctor, lab, nurse and cleaner. Doctor and nurse give their
  Profile tab to Chat (Profile opens from the avatar, `/{role}/profile`); lab keeps six tabs; cleaner is
  Tasks · Chat · Notifications · Profile. Thread `/{role}/chat/{groupId}` full screen, long-press
  Reply/Copy/Edit/Delete, tap a quote to jump. The listener service shows a quiet `bismi_general`
  notification per group (payload `chat:{id}`, tap opens the thread) unless that thread is on screen
  (`chatFocus` command). Missed chat while offline is not caught up — the unread badge shows it.
- Not built (v2): attachments, typing indicators, @mentions, read receipts, calls.

## Documents library

All generated PDFs save to documents/patients/{id}/ and register in saved_documents. Old PDFs are
overwritten on regeneration of the same kind+ref+date. Migration 040 (v44).

- **Layout.** `documents/patients/{patient_id}/{YYYY-MM-DD}_{kind}_{ref}.pdf` beside the database
  (`ref` = `visit-142`, `order-38`, `surgery-5`, `us-9`, `request-3`, `transfusion-4`, `patient-42`;
  date = host local day). `saved_documents.file_path` is relative to `documents/patients/`, unique;
  a regeneration rewrites the file and refreshes the row (`document_repo::upsert`). Never bytes in the DB.
- **Server decides where.** Clients send only `kind` + `refTable` + `refId`
  (`document_service::save_generated`); patient and visit come from the reference row. A walk-in visit
  with no patient record is refused (`NO_PATIENT_RECORD`). Kinds are a fixed list (`document_service/kinds.rs`
  ↔ `shared/lib/documents.ts`).
- **Money kinds** (invoices, receipt, token, statement, patient summary, visit packet) are saved, listed and
  opened only by desk/finance logins; reads use `gynec_service::access::ensure_patient_read` (doctor scope,
  nurse ward scope). `DOCUMENT_ROLES` = desk, finance, clinical read, lab read, nursing; delete admin-only
  (file + row, audited `document.delete`).
- **Filing never blocks a print.** Every patient PDF opener passes a `DocumentRef` (`renderAndSavePdf`,
  `openPdfBytes/openPdfBlob(…, doc)`, `openHostPdf(path, doc)`); `fileDocument` runs in the background and
  only logs failures. Desktop IPC sends bytes to `save_generated_pdf` or a host path under the data folder to
  `save_generated_pdf_file` (host only); HTTP clients POST the raw PDF to `/api/documents/save?kind=&refTable=&refId=`
  (26 MB limit). Rust-built direct prints of print requests are filed by re-running the read-only builder.
- **Reads.** `list_patient_documents`, `list_visit_documents`, desktop `get_document_path` (opener capability
  allows `documents/patients/*/*.pdf`); REST `GET /api/patients/{id}/documents`, `/api/visits/{id}/documents`,
  `/api/documents/{id}/download`, `DELETE /api/documents/{id}`.
- **UI.** Desktop patient "Documents" tab (`features/documents/`: DataTable, kind facet, visit search, row opens)
  and `VisitDocumentsCard`. Flutter `features/documents/`: Documents tab on the doctor's patient record and the
  nurse admission page, and a list in the visit sheet; opens via `open_filex` from `cache/pdf/{doc_id}.pdf`
  (re-downloaded when the size changed; offline + uncached ⇒ "Not available offline — reconnect to download").
  The cache is cleared on logout (`clearPdfs`) — patient PDFs never outlive the session. Lab has no patient
  page on the phone: the lab order screen's app bar opens `PatientDocumentsPage`. Desk records have the tab too.
- **Recent documents.** `list_recent_documents(limit?)` (`DOCUMENT_ROLES`, default 5, max 20;
  `document_service/recent.rs`): newest rows across patients, each through `ensure_patient_read` and the money
  filter (unreadable rows skipped, never an error). Flutter `RecentDocumentsCard` (collapsed, hidden when empty)
  on the doctor queue, lab Pending, nurse Beds and desk Today.
- **Backup** copies `documents/` next to the database copy as `{backup}_documents/` (`backup_service::copy_documents`).
- Not built (v2): sharing (WhatsApp/email), OCR, finance reports (no patient) are not filed.

## Mobile admin + reception

Mobile admin = read-only. Reception mobile: can create patients and visits. Token numbers are live
immediately; slip is printed at desk. No payments or printing on the phone. Lab ordering
uses scrollable grouped list across all flows.

- **Shells** (`shell_routes.dart` `_deskShell`): Today · Patients · Notifications · Profile (reception adds
  Chat after Patients), homes
  `/admin/today` and `/reception/today`. Record page `/{role}/patient/:id` (`DeskPatientScreen`): tabs Visits,
  Prescriptions, Labs, Invoices (`list_patient_charges`, no collect), Documents, Obstetric (`list_pregnancies`,
  `list_ultrasounds`). No edit, payment, print, void, dispense, settings or user actions on the phone (reception's
  registration below is the one write).
- **Today** (`features/today/`) reads one aggregate, `get_admin_today_summary` (`DESK_ROLES`,
  `services/today_service.rs`, SQL `today_repo.rs`): open shifts (who, how long), revenue by method (payments
  ledger, reversals included, by the shift's business date), patients/visits/tokens, outstanding (all dates)
  and unpaid today, alerts (lab completed today, lab pending, print pending, open tasks, low stock), last 15
  events (payments, visits, lab completions; lab `completed_at` is local and converted to UTC). Taps open
  read-only breakdown sheets. Admin sees Revenue/Patients/Outstanding/Waiting + alerts + activity; reception
  sees Waiting/Unpaid/Patients/Appointments + the appointments list + "Lab tests & prices".
- **Appointments**: `get_appointments_for_date(date?)` (`DESK_ROLES`, blank = today) = visits whose
  consultation or prescription `follow_up_on` is the date, one row per visit, with doctor, reason (diagnosis,
  else complaints) and `arrived` (another visit on that date). Tap opens the patient; no check-in on the phone.
- **Patient lookup** (`lookup_patients`, `get_patient_lookup`) is `CLINICAL_READ_ROLES` now (doctor, admin,
  reception). Desk roles' blank query lists the patients of the newest visits. `PatientLookup.openVisit` is
  today's open visit for any reader; `otherDoctorVisit` stays doctor-only.
- **Reception quick actions** (`desk_quick_actions.dart`): Create Visit, Open visit (consult sheet), Copy CNIC/phone, Call
  patient (`url_launcher` `tel:`, manifest `<queries>` DIAL). Banner: "Payments and printing (token slips
  included) are done at the reception desk." Profile shows `DesktopOnlyCard` with a link that opens the LAN server in a browser.
- **Reception registration** (`features/registration/`, routes `/reception/patients/new`, `/reception/visit/pick`,
  `/reception/visit/new/:patientId`): the desktop's own commands, no new endpoint. New patient (Patients FAB,
  hidden without `edit_patients`; Today "Register Patient") → `check_patient_identity` → dialog "Patient
  exists: …" (CNIC match = use that patient only; phone match = use, or create with `allowSharedPhone`) →
  `create_patient` → visit form. Visit form (patient record "Create Visit"; Today "New Visit" = search first):
  needs the user's **own active** shift from `get_current_shift` (`shiftBlocker`, else "Open a shift on desktop
  first"), on-duty doctor cards (`list_on_duty_doctors`, fee shown), relation chips, notes →
  `create_reception_visit` (visit + token + doctor fee in one transaction; `VISIT_ALREADY_OPEN` asks, then
  `allowSecondVisit`) → big token screen ("Show this number to the patient. Print the slip at the reception
  desk.", Copy, View visit, Register another). The doctor's queue sees the token on its next poll.
- **Permission.** `create_patient` now needs `edit_patients` (`permission_for` + Tauri `require_with`), and so
  does `create_reception_visit` when it carries `newPatient` (checked in `reception_service`). Reception and
  admin hold it by default.
- **Relation.** `visits.patient_relation` (migration 045, v49; `self|spouse|child|parent|other`, NULL from the
  desktop) is set only by `create_reception_visit`'s `patientRelation`, for a family member seen under one
  record. Returned on `ReceptionVisitResult`; not shown anywhere yet.
- **Online only.** Any network failure shows "Cannot register offline. Connect to hospital WiFi." — no queue.
- **Reception lab price list** `/reception/lab-tests` (`LabTestsScreen`): browse with prices and build a
  local estimate (`orderTotals`); nothing is submitted. Money on the phone only through `shared/money.dart`.

## Walk-in lab receipt

Walk-in lab receipt (80mm) with reporting time; reception prints on desk thermal. Lab phones register walk-ins
money-free and reception collects. Reporting time = max test turnaround + 10% buffer. Migration 046 (v50).

- **Flow.** `/queue` → "Walk-in Lab Patient" (`features/walkin-lab/`, `WalkinLabDialog`: Patient → Tests →
  Payment). `create_walkin_lab_visit` (`DESK_ROLES`; `edit_patients` for a new patient, `record_payment` when
  money is taken) runs in one Immediate transaction: patient (`register_in`, same conflicts as the desk), visit
  with **no doctor and no token** (`visits.visit_type = 'walkin_lab'`), `lab_service::create_order_in` (its
  charges), one counter payment spread oldest charge first through `payment_service::record_in`, and the
  reporting time stamped on `lab_orders.report_due_at` (host local time). Part payment allowed; the slip then
  prints the balance. Never in the doctor queue; the lab sees the order like any other.
- **Reporting time** (`walkin_lab_service/turnaround.rs::compute_reporting_time`): per test
  `lab_tests.turnaround_hours`, else its category's `lab.turnaround.{category}_hours` (category matched like
  the catalogue tabs), else `lab.turnaround.default_hours`; the slowest test wins; `× (1 + buffer_percent/100)`;
  rounded **up** to the next 15 min. Printed as "Today, 6:30 PM" / "Tomorrow, 11:00 AM" / "Sat 12-Dec, 2:00 PM"
  (within a week) / "18-Dec-2026". Settings → Lab → Reporting Times (admin). No per-test editor yet.
- **Paper.** One model (`receipt.rs`) drawn twice (`receipt_print.rs`): 80mm PDF (auto height, credit via
  `ThermalDoc::with_credit`) and ESC/POS (credit as last line). Kind `walkin_lab_receipt_80mm` ships on
  `printpdf`; the pdfme built-in (`scripts/walkin-lab-receipt-builtin.mjs`, fixed 140 mm, ~12 tests) is
  opt-in. Desktop host prints ESC/POS to the token-slip printer (`print_walkin_lab_receipt`, PDF fallback);
  confirm opens the PDF. Filed as document kind `walkin_lab_receipt` (money kind). A PDF failure never undoes
  the visit — "Print slip again" retries.
- **LAN/phone bytes.** `GET /api/walkin-lab/{visitId}/receipt-pdf` (PDF) and `GET /api/thermal/walkin-lab/{visitId}`
  (raw ESC/POS for a Bluetooth printer), both `DESK_ROLES`.
- **Lab phone walk-in** (`flutter-app/lib/features/lab_walkin/`, `/lab/walkin`, "Walk-in" FAB on the lab Queue):
  patient form (registration's `NewPatientFields`) → `LabCatalogBrowser` without prices → `create_lab_intake`.
  Decided: **register on the phone, reception collects** — lab keeps no money and no shift. Every lab intake
  (desktop `/labs/intake` too) is now a `walkin_lab` visit with `report_due_at` timed from registration, and
  returns `reportingTime`/`reportingAt` (no prices). Shared phone asks "Same person?" (`existingPatientId` or
  `allowSharedPhone`). Reception's billing handoff opens the visit, which shows "Print walk-in receipt (80mm)"
  for `visitType = 'walkin_lab'` (and hides "Print token slip"); `Visit.visitType` is on every visit read.
- **Not built:** Bluetooth printing on the lab phone. The receipt carries prices, which the lab role never
  receives, so the phone does not print it; the ESC/POS endpoint stays `DESK_ROLES`.

## OPD vitals + prescription extras

OPD vitals via patient_vitals.visit_id; prescription PDF shows this-visit vitals + advised tests, controlled by
settings. Migration 048 (v52). Completion can require vitals and a doctor can record them directly: migration 068.

- **Table.** `patient_vitals` was rebuilt: `admission_id` nullable, new `visit_id` and `height_cm`, and
  `CHECK (admission_id IS NOT NULL OR visit_id IS NOT NULL)`. Admission vitals are unchanged (`nursing_repo` still
  writes and reads by admission only); OPD rows have `visit_id` and no admission (`opd_vitals_repo`).
- **Service** `services/opd_vitals_service.rs`: `record_opd_vitals(visitId, vitals)` (`OPD_VITALS_RECORD_ROLES` =
  nurse, admin, **or doctor** — a union added by migration 068, never a replacement: nurse stays able to record;
  visit not cancelled, not `ipd`, business date = today: `VISIT_CANCELLED`, `VISIT_IS_ADMISSION`,
  `VISIT_NOT_TODAY`; same validation as the ward via `nursing_service::clean_vitals`; audit
  `nursing.vitals.record_opd`), `get_visit_vitals(visitId)` (`NURSING_READ_ROLES`, doctor read scope, newest first),
  `get_today_opd_vitals_queue` (`NURSING_ROLES` only — the nurse's own queue, not the doctor's union).
  Vitals are optional by default — see the mandatory-completion rule below, off until an admin opts in.
- **Phone.** Nurse tab "OPD" (`features/opd_vitals/`, `/nurse/opd`, badge = visits without vitals): search name/token,
  Needs vitals / Done today, polls 30s. The form is the ward's `VitalsForm` with `opdVitalFields` (temperature typed
  in °F, converted to °C by `toServerVitals`; height row). Doctor consult shows `ConsultVitalsCard` under Patient,
  with amber/red abnormal-vitals badges (`vitalsBadges`, same thresholds as `get_vitals_thresholds`) and, when
  vitals are missing, both "Request vitals from nurse" and "Record vitals" (opens the same `VitalsForm`).
- **Desktop.** `ConsultVitalsCard` (`src/features/opd-vitals/`) in `ConsultationDialog`. Both doctors' cards have
  "Call Nurse for Vitals"/"Request vitals" = `create_task` to role `nurse` ("Vitals needed · {patient} · {token}",
  visit-linked, 2 h) and a "Record vitals"/"Edit" button opening `RecordVitalsDialog` (new — the desktop had no
  vitals-entry form anywhere before this; it posts to the same `record_opd_vitals` endpoint the nurse's phone
  uses). Abnormal readings get an amber or red card border and badges, from the shared `vitalsBadges()`
  (`features/opd-vitals/lib/vitalsBadges.ts`) against the server's `get_vitals_thresholds` — the same settings-
  backed numbers the Flutter `opd_vitals_rules.dart::vitalsBadges` reads; change both together.
- **Mandatory completion.** `vitals.opd_required` (migration 068, **seeded `false`** — turning it on is an
  admin's deliberate choice once nurses are trained on the OPD vitals tab, Settings → Doctors → "OPD vitals";
  day-1 doctors must never be blocked by a workflow nobody has been shown yet). While on, `consultation_service::
  save` refuses `complete: true` on an `opd`/`walkin_lab` visit with no `patient_vitals` row with code
  **`OPD_VITALS_REQUIRED`** (a new, distinct code — never reuse `VITALS_REQUIRED`, which means "this vitals
  *submission* was entirely blank" in `nursing_service/vitals.rs`, an unrelated check). `home_visit` and `ipd`
  visits are exempt by visit type; a cancelled visit never reaches the check at all (`assert_not_cancelled_on`
  already refuses the whole save first). A role in `vitals.waiver_roles` (JSON array, seeded `["admin"]`) may
  pass `vitalsWaiverReason` to complete anyway; always audited as `vitals.waived`, never silent. Frontends read
  `get_opd_vitals_requirement` (`NURSING_READ_ROLES`) and disable "Complete consult" with a tooltip — never
  hidden — leaving Request/Record available either way (`ConsultActionBar.tsx` desktop, `action_bar.dart` +
  `consult_editor.dart` Flutter).
- **Desktop waiver button.** `ConsultationDialog.tsx` shows a second, amber-styled "Complete without vitals
  (admin)" button next to the disabled Complete button only when vitals are actually missing on an OPD visit
  *and* the signed-in user's role is in `vitals.waiver_roles` — a non-waiver role (the common case) sees
  nothing extra, not even disabled. Clicking opens `VitalsWaiverDialog.tsx` (reason textarea, 10-char minimum,
  required), which calls `save_consultation` with `vitalsWaiverReason` set — the same backend path above, so
  it is still always audited as `vitals.waived`. Not built on Flutter: admin's phone role is read-only
  (`Phone: read-only Today + patients` in the role matrix) and never reaches the consult editor, so there is
  no phone equivalent to add.
- **Prescription.** `get_prescription_print_data` carries `vitalsLine` (newest reading of this visit only) and
  `investigations` (single tests by name, profiles once as "{name} (Profile)", cancelled orders left out). Wording
  lives in `opd_vitals_service/print.rs`, used by both engines: pdfme draws `vitalsBox`/`vitalsText` above the
  sections (page 1 only; an older saved template falls back to the section-label style), printpdf a gray note under
  the summary and an "Investigations advised" section. Settings → Doctors → Prescription printing:
  `prescription.show_vitals`, `prescription.show_advised_tests` (default on).

## Earnings (doctor + staff shares)

Earnings: accrual on billed service date. Share % stored per doctor/staff. Base salary monthly shown separately.
Migration 047 (v51).

- **Config.** `doctors`: `share_enabled`, `consultation/lab/home_visit_share_percent` (0–100), `home_visit_enabled`,
  `base_salary_paise`; `staff`: `share_enabled`, `lab_share_percent` (technician and nurse only; never accountants).
  Every save also writes a dated `share_rates` row (`effective_from` = host local day), and a day is priced with the
  newest row on or before it, so a change is **never retroactive**. Admin only, audited `earnings.config`
  (`services/earnings_service/compensation.rs`). UI: Settings → Doctors / Staff edit dialogs, "Compensation".
- **Ledger** (`earnings_service`, SQL `earnings_repo.rs`): billed = non-voided charges on non-cancelled visits, dated by
  the visit's shift business date. Doctor consult = `doctor_fee` on ordinary visits, lab = category `lab` on their
  visits, home visit = `doctor_fee`/`other` on `visit_type = 'home_visit'` visits (desk "Home visit" toggle, only for
  doctors with `home_visit_enabled`). Staff lab share = the whole hospital's lab billing that day × %. Share =
  `round(billed × pct / 100)`. "Collected" is shown beside billed (SUM of every payment row, reversals included).
- **Reads.** `get_all_earnings_for_date`, `get_doctor_earnings_range`, `get_earnings_visits` (admin +
  `view_reports_financial`; `/earnings`, day record strip); `get_my_earnings`, `get_my_earnings_visits` (own only;
  staff never see revenue). Flutter `features/earnings/`: card on the doctor queue and lab Pending (hidden without a
  share), `/{doctor|lab}/earnings` range screen.

## Home visits

Reception schedules a home visit through its own dialog, not the `NewVisitDialog` toggle. Doctor
and nurse are each optional; at least one is required. No queue token is ever issued, even with a
doctor assigned — see below.

- **Separate from the toggle.** The existing `NewVisitDialog` → `VisitFields.tsx` "Home visit"
  toggle (migrations 047/049) still works and still requires a doctor; `VisitFields.tsx` now carries
  a note pointing reception at the new dialog instead. `ScheduleHomeVisitDialog`/`ScheduleHomeVisitForm`
  (`src/features/home-visits/`, on `/queue`) mirrors `PatientEntryForm`'s find-or-create patient flow,
  then `HomeVisitFields`: doctor `Select` (filtered to active + `home_visit_enabled`), nurse `Select`
  (on-duty), required address (2+ lines) and date/time (default tomorrow 10:00), required
  `ControlledMoneyInput` charge (pre-filled from `home_visit.default_charge_paise`, migration 049;
  reception can still change it), optional notes. The form's zod `.refine` requires at least one of
  doctor/nurse.
- **`home_visit_service::schedule`** (`services/home_visit_service.rs`, `DESK_ROLES`, new Tauri/HTTP
  command `schedule_home_visit`): refuses a doctor without `home_visit_enabled` (`HOME_VISIT_DISABLED`)
  and a nurse with no active staff row; resolves/creates the patient; `create_in` with
  `doctor_id: Option<i64>` (already nullable — no new column); stamps `home_visit_address`/
  `_scheduled_at`/`_nurse_id` (migration 049 columns, reused, not duplicated); books one visit charge,
  category `doctor_fee` when a doctor is assigned else `other` (matches the Earnings section's existing
  accrual rule). After commit, creates a `staff_tasks` task (title `"Home visit · {patient} · {when}"`,
  `target_visit_id`, 4h expiry) for the doctor and/or nurse via the existing `task_service::create_task`
  — no new notification path.
- **No queue token, ever** — not even with a doctor assigned, which is a deliberate departure from a
  literal "token if doctor assigned" reading. `queue_service::issue_in` requires the doctor on duty
  *right now* and hands out a sequential walk-in position; neither makes sense for a visit scheduled
  for a future date/time at the patient's home. A home visit is never in today's physical queue.
- **Doctor and nurse share one authorization + one screen.** `nurse_duty_service::require_assigned`
  now allows admin, the assigned nurse (`actor.staff_id`), or the assigned doctor (`actor.doctor_id`)
  — not nurse-only as before. `HOME_VISIT_ROLES = [Nursing, Consult]` (a union, `auth.rs`) gates
  `start_home_visit_nurse`/`complete_home_visit_nurse`/`get_home_visit`; the Tauri/HTTP command names
  keep their historical `_nurse` suffix on purpose so the shipped nurse app needed no changes. Flutter
  `HomeVisitScreen` (`features/home_visit/`, route `/home-visit/:visitId`) is shared by both: address
  (tap opens Maps), scheduled time, Start/Complete, and a role-conditional extra button — "Consult"
  for the doctor (`context.push('/doctor/visit/$visitId')`, reusing the existing consult screen, never
  duplicated) and "Record vitals" for the nurse (reuses `showOpdVitalsForm`/`VitalsForm`, same OPD
  vitals widget, not a new one). `TaskCard` opens it by tapping a home-visit task
  (`task.title.startsWith('Home visit')` + a non-null `targetVisitId`); the nurse's ward
  `HomeVisitBanner` opens it on tap too, unchanged otherwise (Start/Complete inline, as before).
- **OPD vitals on a home visit are dated by the visit's scheduled date, not its booking shift's
  business date.** `record_opd_vitals`'s "must be today" check (`opd_vitals_service::record`) reads
  `business_date` from the shift that was running when reception *booked* the visit, which for a home
  visit scheduled days out is already stale by the day the nurse actually goes. For
  `visit_type = 'home_visit'` the check instead compares today's date against
  `home_visit_scheduled_at`'s own date; every other visit type is unchanged. Still `VISIT_NOT_TODAY`
  if that date isn't today.
- **Not built:** a printed home-visit slip/template; a desktop "Home Visit" card on `VisitDetailPage`
  (`useHomeVisit` exists for this but nothing consumes it yet).

## Lab result-entry lockdown

Lab result entry is lab+admin only; reception and doctors read the same lab queue but cannot act
on it. The backend gate already existed (`capabilities_for` in `auth.rs` maps `record_lab_result`,
`set_lab_order_status`, `refuse_lab_item` and `approve_print_request`/`reject_print_request` to
`LAB_ROLES` = `[Capability::Lab]`, checked by every Tauri command and by `server/dispatch.rs`
before the service runs — `auth.rs`'s `command_matrix_is_explicit` test now asserts reception and
doctor fail that check for all four, and lab/admin pass). What was missing was the frontend's
other half: `LabOrderCard`/`LabOrderDialog` (shared by the desk's `/labs` page, the patient's Labs
tab and, until now, reception's and the doctor's own view of the same page) rendered the "Mark in
progress/Complete/Cancel order" buttons, an editable status `<Select>`, and live result-value/notes
fields for whoever had the dialog open, with no role check — a reception or doctor user saw working
controls that would 403 on submit. Both now gate on `canRefuse` (`canAccess(user?.role, LAB_ROLES)`)
and show plain text instead. `role_default_permissions` already matches the requested matrix exactly
(verified against a fresh migrated DB): reception and doctor hold `view_lab_orders` only, lab holds
`enter_lab_results`/`approve_print_lab`; the permission catalogue has no `manage_lab_tests` grant
for lab by default (`create_lab_test`/`update_lab_test`/etc. are gated by role alone, since the
additive-permissions layer isn't wired to them — see the Permissions layer invariant), and no
`collect_vials`/`print_lab_reports`/`request_lab_print` permission rows exist at all: vial
collection and print requests are gated by `VIAL_ROLES`/`PRINT_REQUEST_ROLES` capabilities, not by
a named permission. `mark_dispatch_received` stays `VIAL_ROLES` (lab **and** desk) on purpose —
desk/reception physically receives external-lab packages back, per Sample tubes + external lab —
so it was not narrowed to lab-only.

## Referral tests (IDC)

Referral tests: visibility='lab_only' hidden from reception/doctor. Shared to external lab via WhatsApp URL, not API.

- `lab_tests.visibility` (`all|lab_only`; VITD, VITB12, HBA1C, TSH, T3, T4 seeded lab-only). `list_lab_tests` drops
  lab-only rows for every role but admin/lab, and `create_lab_order` refuses them (`LAB_ONLY_TEST`). An update without
  `visibility` keeps the stored value.
- **Order** `create_referral_order` (`LAB_ROLES`, `services/referral_service.rs`): a visit from today's queue, a patient's
  open visit, or a new walk-in lab visit; only lab-only tests (`NOT_A_REFERRAL_TEST`); `lab_orders.is_referral = 1`,
  charges like any order, so reception collects. Audited `referral.created`.
- **Share.** The server builds the text and `https://wa.me/{number}?text=…` (`referral_service/message.rs`, settings
  `whatsapp.enabled/idc_number/idc_name`, Settings → Notifications). Clients only open the link; staff press Send in
  WhatsApp. `mark_referral_shared` stamps `referral_shared_at`, audit `referral.shared`. The lab never gets prices in a
  DTO; the amount is only inside the message text. Desktop: Referral column/badge with Share on lab orders; Flutter
  "Referral Tests" on lab Pending → `/lab/referral`.

## Lab ordering (grouped list)

- **Desktop `/labs/order?visitId=`** (`OrderLabTestsPage`, `DESK_ROLES`, sidebar "Order Lab Tests"): patient
  picker → the patient's open visit, or "Create walk-in lab visit" (`create_visit`, no doctor, no token) →
  `LabTestBrowser` → chips → summary (tests subtotal, profiles subtotal, total) → "Order and collect payment"
  (`create_lab_order`, then `BulkCollectDialog` with that visit's collectable charges) or "Order and pay later".
  Visit detail's "Order lab tests" links desk roles here; clinical roles keep `NewLabOrderDialog`.
- **`LabTestBrowser`** (`features/labs/components/test-browser/`): one search over three tabs — Individual
  Tests grouped by catalog category (collapsible, [+ Add]), Profiles as cards (count, price, savings; one item,
  chip "(profile)"), Frequently Ordered (`list_frequent_lab_tests`, `LAB_READ_ROLES`: top 20 single tests
  ordered this calendar month, profile items and cancelled orders left out). `useTestSelection` drops single
  tests a newly added profile covers; totals come from `order-totals.ts` (server charge rules). Used by the
  order page, the doctor's dialog and lab intake. No schema change to `lab_tests`/`lab_profiles`.
- **Flutter** `features/lab_catalog/`: `LabCatalogBrowser` (same tabs, `lab_catalog_logic.dart` mirrors the
  grouping and totals) in the doctor's consult picker (no prices) and reception's price list.

## Permissions layer

Permissions are additive: role check AND permission check, both must pass. Admin is implicit.
Migration 042 (v46). Details and diagram: `docs/architecture.md` → Permissions layer.

- **Tables.** `permissions` (60, by category), `user_permissions` (grants), `role_default_permissions`
  (keyed by role profile), `permission_audit` (append-only; one user or one role per row).
- **Check.** `services/permission_service.rs` (`has_in`, `require` → `PERMISSION_DENIED` 403); admin
  ⇒ true in code. Command table `auth/permissions.rs::permission_for`, applied by the dispatcher after
  the capability check; Tauri commands use `auth::require_with(state, CAPS, "perm")`.
- **Wired:** payments (record, bulk collect, reverse, void), finalize/reopen day, blood match + verify,
  user CRUD, settings/PDF template writes, permission changes, backup/restore, generated reports
  (`export_data`), `update_patient`. The rest of the catalogue is not wired yet.
- **Seed = today's behaviour**, enforced by a test: each wired permission is a default for every
  profile whose capability ceiling reaches the command. A grant never lifts a user past their role.
- **UI.** Settings → Permissions (role defaults with double confirm, user overrides, audit log);
  `usePermission` / `<RequirePermission>` disable with a tooltip, never hide. Flutter
  `features/permissions/` (in-memory `myPermissionsProvider`, `PermissionGate`, Profile → My permissions).

## First-run seed + forced password change

Setup wizard: admin → "Load Bismi defaults" (ticked) → one-time credentials screen. Migration 044 (v48).

- **Seed** (`services/seed_service.rs` + `data.rs`, `status.rs`; commands `seed_bismi_defaults`,
  `is_bismi_seeded`, `get_seed_status`, all admin): 5 doctors with logins, 3 wards / 8 beds, 5 staff
  (nurses on Ward A) with logins, one Immediate transaction, `setup.bismi_defaults_loaded = 'true'`,
  audit `seed.loaded`. Each login hashes the default password with its own salt and has
  `must_change_password = 1`. No admin, shifts, salaries or phones. `get_seed_status.preview` feeds the
  wizard list, so the names are never copied into TS.
- **Forced change.** `must_change_password` (since 003) → `RequireAuth` sends the SPA to
  `/change-password`, Flutter to its own screen. `change_password` ends every session, so the SPA
  signs straight back in with the new password (`changePasswordAndSignIn`) and lands on the role home.
  Audited `user.password_change`; passwords take no whitespace. Sidebar key icon opens it any time.
- UI: `features/setup/` (`BismiDefaultsStep`, `SeedCredentialsScreen` with Copy all / Download TXT /
  Print slips, `SeedStatusCard` in Settings → About), wizard in `features/auth/SetupPage.tsx`.

## System tray + auto-start

System tray always present. Close minimizes to tray (configurable). Auto-start on Windows boot uses
tauri-plugin-autostart.

- **Code** `src-tauri/src/desktop/` (`tray.rs`, `window.rs`, `prefs.rs`), commands `commands/desktop.rs`
  (device-local IPC like `get_local_ip`, no session check, never over HTTP); SPA `src/features/desktop/`
  (Settings → General, `DesktopHost` in `AppShell`: tray listener + one-time admin `AutostartPrompt`).
- **Window starts hidden** (`visible: false`, label `main`); setup shows it unless launched with
  `--minimized`, which only the auto-start entry passes — a first run always shows the window.
- **Prefs are per PC**, not in the database: `desktop-prefs.json` (store plugin) holds `minimizeToTray`
  (default true, read on every close) and `autostartConfigured` (prompt asked). Auto-start state is the
  OS entry itself (`autolaunch().is_enabled()`).
- **Tray:** left click toggles, double click shows; menu Open Bismi · Server: Running/Off · Check for
  Updates (emits `tray:check_updates` → `/settings/about`) · Quit Bismi (`app.exit(0)`). Never remove it.
- **Single instance** (`tauri-plugin-single-instance`): a second launch focuses the running window
  instead of failing to bind 3777. There is no auto-updater plugin yet; "Check for updates" is About.

## Sample tubes + external lab

Tubes per test, collected by barcode; referral tubes go to the external lab in a dispatch. The lab never
sees money. Migrations 050–052.

- **Tables.** `vial_types` (code unique, cap colour `#RRGGBB`), `lab_test_vials` (test → tube, volume mL,
  quantity 1–5), `visit_vials` (`collected → dispatched_external | rejected`, barcode unique, UTC
  `collected_at`), `test_vial_assignments` (tube ↔ order item), `external_lab_dispatches`
  (`dispatched → received | cancelled`), `external_dispatch_vials` (a tube is in one dispatch only),
  `lab_tests.external_cost_paise` (what the external lab charges the hospital; never on a lab DTO).
- **Requirements** (`vial_service::collection`): live order items (order not cancelled, item not refused,
  not auto-computed) grouped by (tube type, referral); quantity and volume are the largest any test asks.
  Barcodes 3–40 printable ASCII, upper-cased; blank only while `lab.vial_barcode_required = 'false'`
  (then `V{visit}-{n}`). `VIAL_BARCODE_TAKEN`, a tube no test needs is refused. Reject = lab, reason required;
  a rejected tube counts as not collected, so the desk draws again.
- **Dispatch** (`vial_service::dispatch`): only collected referral tubes not already sent
  (`VIAL_NOT_DISPATCHABLE`); lab name from `whatsapp.idc_name` (else "IDC"); also sets the order's
  `referral_sample_collected`. Cancel puts the tubes back; a paid dispatch cannot be cancelled. The bill
  (`record_dispatch_payment`, desk) is a `supplies` expense on the actor's running shift (needs an active
  session, refused on a finalized day), booked once (`DISPATCH_ALREADY_PAID`). `expectedCostPaise` = sum of
  the tests' external costs. Cost fields are `null` for roles without desk/finance.
- **Roles:** `VIAL_ROLES` (lab, desk) collect/dispatch/receive/cancel; `VIAL_READ_ROLES` read an order's
  tubes; tube types and per-test tubes `LAB_ROLES`; costs `ADMIN_ONLY`; bill `DESK_ROLES`.
- **UI.** Desktop: "Samples" on the visit Labs card and the lab order dialog (`features/vials/`),
  `/labs/dispatches` (lab + desk; desk records the bill), tubes on the test editor, Settings → Tubes &
  External Lab (types, external costs). Flutter `features/vials/`: tubes card on the lab order (reject),
  "External Lab Tubes" on lab Pending → `/lab/dispatch`.

## Consult library, drug picker, name suggestions

Migrations 055–058, 061. Code `services/catalog_service/` (`suggestions.rs`, `drugs.rs`, `names.rs`, `history.rs`).

- **Phrases** (`consult_suggestions`, categories complaint/examination/diagnosis/advice/followup_note):
  `get_suggestions` (consult/prescriber), best first; a completed consult bumps every line that matches a
  phrase exactly (`learn_in`, inside the save transaction) — free text is never added by itself.
  Desktop `SuggestionStrip`, Flutter `SuggestionChips` (match the line being typed; a pick replaces it).
  Unchanged by the FTS5 work below — it is a different, phrase-level suggestion system.
- **Drugs**: `search_drugs` on `common_drugs` (brand prefix via FTS5, then generic prefix via FTS5 — every
  brand of that generic — then a generic-contains fallback; preferred and most used first within each
  tier); a pick sets `prescription_items.drug_id` and the server copies brand/generic/form/strength/
  pregnancy label at save. Typing after a pick clears `drugId`. Desktop only (`DrugSuggestionStrip`); the
  phone still suggests from the patient's earlier prescriptions.
- **Names**: `search_name_suggestions` completes the last word from `pakistani_names` via FTS5 prefix
  match, falling back to a substring LIKE (desktop registration, new patients only). Triggers at 1+
  characters, not 2+.
- **Search index + per-user recents** (migration 061, `history.rs`): `pakistani_names_fts` /
  `common_drugs_fts` are FTS5 *external content* tables (`content = 'pakistani_names'` /
  `'common_drugs'`, synced by `_ai`/`_ad`/`_au` triggers) — prefix queries run in well under 1ms even
  cold, so there is no need for a second, smaller index. `common_drugs_fts` excludes
  `is_generic_entry = 1` rows, same as `gynec_repo::active_drugs`. **Gotcha**: a bare
  `SELECT COUNT(*) FROM common_drugs_fts` (no `MATCH`) reads through to the backing content table on an
  external-content FTS5 table, not the real index — it is not a way to check what got indexed; use a
  `MATCH` query for that. `search_history` (`entity_type` `name`|`drug`) records every pick
  (`record_drug_pick`, the new `record_name_pick`) and ranks that user's own last 50 picks first on a
  later matching search (`reason: "recent"` in the response; `"brand"`/`"generic"`/`"match"` otherwise).
  A rollback test that drops later-migration schema to simulate an upgrade
  (`payments_migration_tests::dropping_the_ledger_restores_the_legacy_totals`) now also drops the FTS
  tables/triggers/`search_history`, or re-running migrations on top fails with "table ... already exists".
- **Client recents cache** (`features/catalog/lib/recentsCache.ts`): a user's last 200 picks per kind,
  in `localStorage` (no new dependency — no Zustand/Fuse.js), read synchronously so "Recent" rows render
  before the 250ms-debounced server call resolves; the server's own `search_history` ranking is the
  cross-device source of truth and wins once it answers. `useComboboxNav`
  (`features/catalog/hooks/useComboboxNav.ts`) is a small shared ↑/↓/Enter/Tab/Esc handler for both
  strips: the underlying `<Input>` never loses focus or gets wrapped in a combobox component, so a global
  `keydown` listener is attached only while a dropdown is open (**known gap**: it does not reposition the
  caret after a pick, and does not open an empty-state list on focus before any character is typed — both
  listed as not implemented rather than silently skipped). `NameSuggestionStrip`/`DrugSuggestionStrip` are
  now absolutely-positioned dropdowns (the parent wraps the `<Input>` in a `relative` div), not inline
  chip rows; `DrugSuggestionStrip` groups brands under a generic once 3+ share it in the current result,
  shows `pregnancySafe` as a pill (advisory, same rule as `DrugSafetyNote`), and offers "Add '…' as custom
  medicine" when nothing matches. `apiCall` has no `AbortSignal` plumbing, so there is no true in-flight
  request cancellation — debouncing plus TanStack Query's per-key caching keeps a stale response from ever
  reaching the screen, but it still completes on the wire.
- **Bulk import** (migrations 059/060): `scripts/import-bulk-data.mjs` fetches two real datasets —
  HuggingFace `muhammadUsman31254/urdu-english-name-variants` (names) and
  `opendoc-pakistan/pakistan_drug_registry` (essential-medicine generics + branded products) — and
  regenerates `059_bulk_pakistani_names.sql` / `060_bulk_common_drugs.sql`. The npm package
  `pakdatakit` has no name data (it's a CNIC/phone/IBAN validation utility) and was dropped as a
  source. The two drug files share no join key: `is_generic_entry` rows (generics) and brand rows
  are independent, and a brand's `generic_name` is set only on an unambiguous word-overlap match,
  tagged `source = 'fuzzy-match-unverified'` for a human to review — never guessed further, because
  this table feeds the pregnancy drug-safety advisory. `gynec_repo::active_drugs` (the advisory
  matcher) excludes `is_generic_entry = 1` rows on purpose: a generic-only row's `name` would
  otherwise satisfy the brand-prefix rule and outrank a real branded match. Bulk-imported names get
  `frequency = 0` so the curated 057 seed names keep autocomplete priority. Real yields from these
  two datasets are far below the dataset-size numbers a first pass assumed (1,119 base names before
  variant expansion, 398 generics, 321 branded products) — don't re-run expecting it to reach a
  fixed target; it's a straight re-fetch, idempotent against the seed and against itself.

## Expense attribution

An expense may name a staff member or doctor and a kind (`general`, `salary_advance`, `reimbursement`,
`bonus`, `penalty`, `loan`, `training`, `other`). Migration 054. `expense_service/attribution.rs` checks the
person exists; reads carry `attributedToName`. `list_expense_people` (finance) gives names only — the staff
list itself (salaries) stays admin-only. `list_expenses` takes optional filters
(`attributedToType/Id`, `expenseKind`, `startDate`, `endDate`).

## Doctor availability on the visit form

Reception uses button-based shift open/close (no QR). Doctor duty status is separate from
attendance check-in. Lab result entry is lab+admin only.

`list_available_doctors` (desk): every active doctor with `onDuty`, `availableNow` and a status note
("On duty", "Off duty", "Off duty · {reason}", "On home visit", "Not checked in"). The reception visit
form lists them all, on-duty first; off-duty doctors are shown but not selectable (the server refuses
them with `DOCTOR_NOT_ON_DUTY`) — reception books a patient to a doctor who will actually be seeing
them, not one who stepped out, so this stays even though the doctor "may be back soon".

- **Reception's own shift (migration 062 area, `attendance_service.rs`, `shift_service/close.rs`).**
  Reception works a fixed desk, so its own check-in/out and shift close never need the attendance
  QR or an OTP — a plain button, `method = 'manual'` in `attendance_events`. `attendance_service::
  check_in` exempts `Reception` the same way it already exempted `Admin`/the station's own loopback
  IP; `check_out` has a new `check_out_manual` path for it. `shift_service::close::close_inner` adds
  a `reception_button` branch beside the existing admin bypass — same `checkout = !is_admin`, so
  reception's attendance still gets checked out. **Never extended to doctor, lab, nurse or
  cleaner** — they keep scanning the attendance station's QR exactly as before; the station itself
  (`AttendanceQrCard`, `/attendance-qr`) stays on the reception dashboard because reception is the
  one issuing codes for everyone else, not scanning its own. Desktop UI: `DutyStatusButton` renders
  a `ManualDutyButton` for reception regardless of the global QR setting; `CloseShiftDialog` treats
  reception like admin (`needsProof = role !== "admin" && role !== "reception"`). A few shift tests
  that used reception as a stand-in "ordinary non-admin role" were moved to a pharmacy actor instead,
  since they are about the general QR/OTP requirement, not reception specifically.
- **Doctor duty toggle (migration 062, `doctor_service::set_duty`, `duty_status_log`).** `doctors.
  on_duty` already existed (set by `set_duty`, read by `list_available_doctors`/`list_on_duty_doctors`);
  062 adds `off_duty_reason`/`off_duty_since` plus an append-only `duty_status_log` (one row per
  change, by `doctor_id`, not `user_id` — doctors are the entity with the duty flag). Going off duty
  takes an optional reason (`DoctorDutyToggle`'s dropdown: Lunch/Break/Meeting/Home visit/Other) and
  tells every active reception/admin login (`doctor_off_duty`, best-effort — a notification failure
  never blocks the duty change). **Going on duty needs today's attendance check-in, but only when
  the actor is the doctor themself** (`actor.role == Role::Doctor`) — an admin override stays
  unconditional, both because it is a management action and because changing it for admin too would
  have broken every existing test that uses an admin fixture to flip a doctor's duty flag for
  unrelated setup. A doctor going on a home visit already shows as unavailable without touching
  `on_duty` at all: `list_available_doctors` computes `on_home_visit` from the visit itself
  (`visit_type = 'home_visit'`, started and not ended) and that wins over `on_duty` in both
  `available_now` and the status text — so the "auto off duty during a home visit" and "back on duty?
  prompt on completion" the brief asked for were not built as a second mechanism on top of this one.
  Flutter: `features/queue/duty_status.dart` (`DutyStatusChip` on the doctor queue header, a plain
  non-`@freezed` model to avoid a `build_runner` codegen step) reads `/list_doctors` and calls
  `/set_doctor_duty` with the same reason picker as desktop, as a bottom sheet.

## Not built (decided against half-versions)

- **Shift auto-creation at check-in.** Commit `2b9e1f5` built an unsaved `Shift { id: 0 }` and failed every
  check-in with a foreign-key error; check-in is back to the pre-commit behaviour. Auto-opening shifts would
  change the QR, OTP and cash-close rules above and needs its own design.
- **Lab interpretations (053) and prescription "what to expect" / vitals sparkline.** The hand-edited
  template JSON drifted from `scripts/*-builtin.mjs` and printed sample text; templates are as generated.
  The seeded interpretation text also needs medical review before any report prints it.

## Architecture

```
React SPA ──apiCall()──┬─ Tauri IPC  → commands/*.rs ─┐
 (src/shared/lib/api)  └─ HTTP /api  → server/*.rs  ──┴→ services/*.rs → db/ (repositories, SQL)
```

- `src/shared/lib/api.ts` decides between `invokeCommand` (tauri.ts) and `httpCall` (http.ts).
- Tauri commands and Axum handlers are thin. Both call the **same** service function.
- Services hold the business rules. Repositories in `src-tauri/src/db/` hold the SQL.
- Migrations live in `src-tauri/src/db/migrations.rs`. Their order is authoritative (v1…v9+).
- PDFs (invoices, receipts, print packets, reports) are built in Rust: `src-tauri/src/reports/pdf.rs`.
- **Axum serves the SPA via `include_dir`** (`server/spa.rs`): `build.rs` stages `../dist` into
  `$OUT_DIR/spa` (skipping `dist/android` and `dist/desktop`, the APKs/installers) and re-runs when
  `dist/` changes. Binary grows by ~30 MB of web assets. Dev mode uses Vite on 1420; prod (and any
  `cargo build` after `pnpm build`) uses the embedded copy, so an installed exe needs no `dist/` on
  disk. Unknown paths without a file extension → `index.html` (`no-cache`); hashed `assets/*` are
  `immutable`; a missing file is 404; `/api/*` keeps its own not-found. Static files need no auth.
  Without a `pnpm build` the compile still works and the LAN server answers 503.
- Frontend stack:
  - React 18, TanStack Query v5, TanStack Table v8, Zod v4, react-hook-form
  - shadcn (new-york/neutral) on `radix-ui`, Tailwind v4 (CSS-first, `src/styles/globals.css`)
  - next-themes (`.dark` class), sonner, lucide-react
- Long-form rules: `docs/architecture.md`.

## Folder map

```
src/
  app/                 App, providers, router
    layouts/           MainLayout (shift gate), Sidebar, sidebar-nav.ts, MobileHeader, BottomNav
  features/<domain>/   components/ hooks/ api/ schemas/ (+ lib/ where needed)
  shared/
    components/ui/     shadcn primitives + money-input, patient-picker, status-badge
    components/layout/ PageHeader, EmptyState
    components/data-table/ DataTable + toolbar/pagination/column header/faceted filter
    lib/               api.ts, http.ts, tauri.ts, session.ts, utils.ts (cn, formatMoney)
  styles/globals.css   theme tokens, utilities (.tabular, .sidebar-scroll)
src-tauri/src/
  auth.rs              Role enum + role constants + require_any / require_authenticated
  commands/            Tauri commands (thin)
  server/              Axum router + handlers (thin)
  services/            business logic, one file per domain
  db/                  connection, migrations, repositories
  models/              serde structs shared by commands/handlers
  reports/pdf.rs       printpdf builders
docs/architecture.md   detailed rules + full role/command matrix
```

## Invariants (verbatim)

- Shift gate (`no shift open ⇒ only OpenShiftGate renders`)
- Day book math `opening + income − expense − payroll == closing`
- Invoice numbering (`{prefix}-{YYYYMMDD}-{seq}`, issued once at visit completion)
- Auth + session + role matrix (bearer tokens, 12h expiry)
- `command → service → repository` — no SQL in commands, no logic in Axum handlers
- Tauri commands and Axum handlers call the **same service functions**
- Zod at the API layer — every response parsed
- TanStack Query in hooks — no `useEffect` fetching
- shadcn primitives only
- Money in integer paise
- PDFs generated in Rust (`printpdf`) by default; pdfme templates may be opted into per kind only after side-by-side verification (Group 0 relaxation)
- Feature-first folders (`src/features/<domain>/{components,hooks,api,schemas}`)
- One SPA, responsive, role-gated — no `/m/*` fork
- Money formatter: `shared/lib/utils.ts::formatMoney` — no inline `₹`/`Rs.` strings
- Patient picker: `shared/components/ui/patient-picker.tsx` — no inline pickers
- Deletes are admin-only; reception may create/edit its own desk records but never delete
- Never call `invoke()` directly from a component — always through `shared/lib/api.ts`

## Patient billing

Patient billing page: /patients/:id/billing, bulk pay, split payments FIFO, printable statement.

- **Route.** `patients/:id/:tab?` — every patient tab is in the URL; `billing` is finance roles only
  (`rolesForPath`, tab hidden without `canViewBilling`). Header "Billing" button shows the outstanding
  badge; VisitDetail links "View full billing"; `/queue` has the "Outstanding today" card.
- **Reads** (`FINANCE_ROLES`, no shift): `get_patient_billing_summary`, `list_patient_charges`
  (status `all|unpaid|partial|paid` — "unpaid" includes part-paid — dates on the visit's business
  date, `includeVoided`), `list_patient_payments`, `list_outstanding_patients(since)`. A charge on a
  cancelled visit is reported as `voided`. Billed/paid/outstanding exclude voided charges.
- **`collect_bulk_payments`** (`DESK_ROLES`): one Immediate transaction; split total must equal the
  charge total (`BULK_TOTAL_MISMATCH`), each charge at most its balance. Splits are spread oldest
  charge first (business date, then id); a split spanning two charges becomes two ledger rows.
  Every row goes through `payment_service::record_in`, so shift, reference and overpayment rules
  are the same as single collection. `CollectPaymentDialog` is unchanged and still used for one charge.
- **Statement.** Both engines read `get_patient_statement_data` (`statement_data.rs`: standing charges
  whose visit date is in the range, grouped by visit, plus every ledger row on them). Kind
  `patient_statement_a4` ships on `printpdf` (no engine row = printpdf, so no migration):
  `generate_patient_statement_pdf`, browsers `GET /api/patient-statement/{id}?from=&to=`; header only
  with setting `statement.show_hospital_header = true`; footer via `PdfReport::page_footers`. Flipped
  to pdfme it uses the style-sample template from `scripts/statement-builtin.mjs`, laid out by
  `src/shared/lib/statement/` (reuses the prescription `RxCanvas`): visit band repeated with
  "(continued)" across pages, table headers repeated, reversal note, net balance, page X of Y. Its
  header toggle is the `showHospitalHeader` element (`false`). `verify-pdf-templates.mjs` renders a
  short and a 3-page sample.

## Payments

Append-only ledger (`payments`, migration 027). Details in `docs/architecture.md` → Payments.

- **Partial payments.** A charge can have many payments. Its state (unpaid/partial/paid/voided) is
  computed from them on every read and never stored. Overpayment is refused.
- **Corrections are reversals only.** No edit, no delete (database triggers refuse both). A reversal
  is a negative row pointing at the original; `reversed_at` is only a mark on the original.
- **Totals are a plain `SUM(amount_paise)` over all rows. Never add `reversed_at IS NULL`:** it
  would take a reversed payment off twice.
- **The date is the receiving shift's** (`payments.shift_id` → `business_date`), not
  `date(received_at)`, which is UTC. Taking or returning money needs an open shift, so finalized
  days never change. A balance can be collected after the invoice or shift is closed.
- **Expected cash** at shift close = opening + cash payments − shift expenses. Other methods are
  shown for reconciliation, outside the variance.
- **Voiding** a charge with money asks: refund same method, refund another method, or keep it.
  A charge or visit that ever had a payment cannot be deleted.
- Desk roles collect, reverse and void; finance roles read (`/payments`). `visit_charges.paid_method`
  is deprecated: kept for rollback, written and read by nothing.

## Patient registration

Patient registration: CNIC-first, no auto-merge, walk-in exempt with reason. Migration 028 (v32).

- **One screen.** `usePatientRegistration` holds the search box (13 digits = CNIC, 03… = phone, else
  name) and the create form, which opens by itself when nothing matches. `create_reception_visit`
  takes `patientId` or `newPatient` and saves patient, visit and token in one transaction.
- **Server decides, UI explains.** `patient_service/identity.rs`: CNIC taken → `PATIENT_EXISTS`;
  phone taken → `PHONE_IN_USE` until `allowSharedPhone` (which adds "Shared phone with patient #X"
  to notes); CNIC and phone of different patients → `PATIENT_CONFLICT`, no override. The live check
  is `check_patient_identity`. `patients.phone` is not unique, on purpose.
- **One spelling.** Stored as `12345-1234567-1` and `0300-1234567`; compared by digits (+92/0092/0).
- **Edits.** Only a changed phone or CNIC is checked, so old records stay editable. A missing CNIC
  may be added by the desk; changing or removing one is admin-only with a reason. Audit events:
  `patient.create`, `.rename`, `.cnic_add`, `.cnic_change`, `.update`, `.import`.
- **Same-day visit.** `VISIT_ALREADY_OPEN` unless `allowSecondVisit` (shift's business date).
- **History** comes from `get_patient_history` (all visits, money only for finance roles), never by
  filtering `list_visits`, which stops at 500 rows. Reading it also records the "recent" view.
- **Import** (Settings → Data Import, admin): the preview is the real import rolled back.

## Lab report prior results

Lab reports show prior results for numeric and pos-neg tests. Priors up to 5 years old, last 3 by default.

- **One query.** `get_lab_history_for_report(labOrderId)` (`services/lab_history.rs`, re-exported from
  `lab_service`): same `patient_id` (never the name) and `lab_test_id`, completed orders only,
  unrefused non-blank results, completed before this order, within 5 years, oldest first. Text
  tests (Blood Group) never get history. Flags are computed against the range of that order.
- **Both paths.** pdfme: `lab-report-input.ts` prints "Trend: 10.2 → 9.8 → 12.4" (or
  "Previous: Negative", or one prior as "Previous: 98") under the test, a sparkline in the Trend
  column from 2 priors, and "Prior results shown from: …" under the last table. The Rust table
  (`report_service/lab_table.rs`, packet) adds a Trend column only when some test has priors, plus
  the same note. Wording lives in `trendText` / `trend_text`; change both together.
- **Settings → Lab:** `lab.show_prior_results` (default on; off removes the Trend column) and
  `lab.prior_results_count` (1–10, default 3), read through `get_print_preferences`.
- **Never on the lab entry screens** (web or Flutter): history would bias the technician.

## Lab tests + profiles

Lab tests + profiles: two-pane detail UI, formula validation, bundle pricing savings shown.

- **Catalog** (`/labs/tests`, `features/labs/components/catalog/`): category tabs with counts (fixed list in
  `lib/lab-catalog.ts`; stored values matched loosely, "urinalysis" → Urine), search, filter chips, test
  cards left and `TestDetailPanel` right (Basic / Reference ranges inline / Formula / Preview).
- **Locks** (`services/lab_catalog.rs::check_update`, called from `update_test`): once a test has a
  result its code (`LAB_CODE_LOCKED`) and result type (`LAB_RESULT_TYPE_LOCKED`) are frozen; a code
  another formula uses is frozen too (`LAB_CODE_REFERENCED`). `LabTest.orderCount/resultCount` drive the UI.
- **Delete** (`delete_lab_test`, admin) only for a test no order, profile or formula uses; else deactivate.
- **Bulk** (`bulk_update_lab_tests`, `LAB_ROLES`): set/adjust price (admin only, whole rupees),
  category, activate/deactivate; audited `lab.test.bulk`.
- **Seed** (`seed_common_lab_tests`, admin): reruns migration 010's SQL plus a Urine Complete profile;
  codes and names already present are skipped, and a seeded formula whose input was skipped is dropped.
- **Profiles** need ≥2 tests. A priced profile books one charge
  `"{name} (Profile) · individual total Rs …"`; admins must price above 0 and confirm a bundle dearer
  than its tests. Cards show strikethrough sum, bundle price and "Saves Rs X (N%)".

## Emergency trolley

Emergency trolley is a third inventory stream with strict batch/expiry tracking. All restocks require
batch + future expiry. Consuming expired batch is blocked. Migration 030 (v34).

- **Own tables, never `pharmacy_items`.** `trolley_items` (par list: min/par, no stock column),
  `trolley_stock` (one row per item + batch, `qty >= 0`), `trolley_consumption`, `trolley_restocks`.
- **Restock is the only way in.** It deducts the main-pharmacy item through
  `pharmacy_service::record_movement_in` (adjustment, reason `trolley-restock: …`) in the same
  transaction and copies the pharmacy batch onto `trolley_restocks` for traceability. A batch number
  already on the trolley must keep its expiry (`BATCH_EXPIRY_MISMATCH`). Never auto-restock.
- **Out:** consume (`emergency`/`routine`) or dispose. Usable stock excludes expired batches; expired
  ones are disposed whole with notes (`expired-disposal`), never consumed. A visit-linked use adds a
  `pharmacy` charge at the source item's sale price via `visit_service::add_charge_in` (open visit in
  an open shift only); without a visit a patient name is required and nothing is billed.
- **Roles:** `TROLLEY_ROLES` = pharmacy or desk capability (admin, reception, pharmacy); seeding the
  12 common items is admin-only. Expiry windows: `trolley.expiry_warning_days` (90) and
  `trolley.expiry_critical_days` (30), Settings → Pharmacy.
- The trolley does not depend on the night pharmacy, and the night pharmacy never touches trolley stock.

## Night pharmacy

Night pharmacy is a time-based cycle (23:00→08:00), not a shift. Opens automatically from main
pharmacy, returns at 08:00. Migration 031 (v35).

- **Own tables.** `night_pharmacy_items` (the night list; each row restocks from one
  `pharmacy_items` row, `reorder_par`/`max_par`, own sale price), `night_pharmacy_cycles` (one per
  night, `business_date` = the evening it began; one open at a time), `night_pharmacy_stock` (one
  batch per item per cycle) and `night_pharmacy_movements` (`restock`/`dispense`/`return`/`discard`,
  qty always positive). Never the `shifts` table. Night stamps are local time, not UTC.
- **Open** (`open::open_cycle_at`): each active item below par is topped up from its main item
  through `pharmacy_service::record_movement_in` (adjustment, `night-restock: …`), copying the main
  item's `batch_no`/`expiry_on`. Main pharmacy keeps one batch per item, so there is no FIFO across
  main batches. Items without a batch or expiry, expired, inactive or out of stock are skipped with
  a warning; a short restock warns too. Manual open only 30 min either side of `open_time`, once a
  night; admins can force (`force_open_night_cycle`).
- **Close** (`close::close_cycle_at`): every batch with stock goes back to its main item (`return`
  movement, `night return: …`), except batches with `expiry_on < today`, which are discarded.
  Nothing unexpired is ever discarded. Manual close 30 min either side of `close_time` or any time
  after it is due; admins can force.
- **Dispense** (`dispense::dispense_at`): needs an open cycle (`NO_NIGHT_CYCLE`) and, unless the
  cycle was forced, the night window (`MAIN_PHARMACY_OPEN`). Oldest expiry first across batches, or
  one chosen batch; expired batches are skipped or refused (`BATCH_EXPIRED`) and disposed through
  `discard_night_stock`. A visit gets one `pharmacy` charge per item via `visit_service::add_charge_in`
  (paid at once with `paid_method: cash`, else on the bill); a walk-in needs a name and gets one
  `pharmacy` income row (cash/bank/online).
- **Worker** (`worker::run`, every 5 min) is started from app setup, not the LAN server, so it runs
  with `server.enabled` off. It closes a cycle once its morning is due, opens tonight's when none ran
  (not in the last hour before close), never reopens a night that already ran, and notifies pharmacy
  users (else admins) about restock problems and main stock below night par.
- **Discrepancy** = received − dispensed − discarded (movements) − returned − on hand (batch rows).
  Zero for a clean cycle. Shown on `/pharmacy/night/cycles`, Reports → Night pharmacy, and in the PDF.
- **Roles:** `NIGHT_PHARMACY_ROLES` = pharmacy or desk (admin, reception, pharmacy) for the page,
  dispensing and normal open/close; item edits `PHARMACY_ROLES`; force open/close and the PDF admin.
- Settings → Night Pharmacy (`/settings/night-pharmacy`): hours, auto open/close, items, copy from main.

## IV slips and prescriptions

IV slips print 80mm from visit detail. Prescriptions print A4 premium from templates.
Migration 033 (v37). Details: `docs/architecture.md` → IV pharmacy slip, Prescription A4.

- **IV slip.** One combined slip per visit with every IV order, read back out of
  `medicineName`/`dosage`/`frequency` (`iv_slip::parse_item`). **No prices, ever.** The
  verification code is random, stored once in `visits.slip_code`, and shown on the visit's IV
  card for the pharmacy to compare. The host prints ESC/POS to the token-slip thermal printer;
  LAN clients get `GET /api/thermal/iv/{visitId}`. Desk roles only. Phones never print.
- **Prescription.** `prescription_a4` is a style-sample template laid out by
  `shared/lib/prescription/expand.ts` (like the lab report): empty sections are skipped, rows
  continue on page 2 with the header, the signature is on the last page only. Data from
  `get_prescription_print_data(visitId)`: the newest prescription on the visit. PMDC is
  `doctors.pmdc_number`; generic names come from the trolley/night item lists by name. Header
  toggle = the `showHospitalHeader` element's content (`false` by default).
- **Drug purpose is gated off by default.** A catalogue-matched medicine's `indication`/
  `default_instructions` (migrations 056/066) only prints once `prescription.show_drug_purpose`
  (migration 067, default `'false'`) is turned on in Settings → Prescription printing — that
  seeded clinical text has not been reviewed by a medical director yet. `prescription_print.rs`'s
  `show_drug_purpose()` gates whether `catalog_notes` is even looked up for an item; it is not a
  frontend-only hide.
- **Engines.** Both kinds ship on `printpdf`; flip them in Settings → Templates after a side-by-
  side check. There is no `printers.routing` setting: 80mm slips use `print.thermal_printer_name`,
  A4 documents spool to the OS default printer.

## IV fluid/additive catalog and nurse tracking

IV ordering has a fast fluid/additive catalog with defaults and pricing; nurses get a ward-wide
running-IV tracker with pause/resume, notes and a vital log. Migration 064 (v68).

- **Catalog is new, not a rename.** There was no `iv_fluids`/`iv_additives` table before this;
  IV orders were (and still are, for a plain free-text order) just `medicine_name`/`dosage`/
  `frequency` on `iv_recordings`. `iv_fluids` (defaults, price, `common_additive_ids` JSON) and
  `iv_additives` (default dose, price) are a seeded catalog (NS/RL/D5W/D10W/D5NS/D5RL/Half-NS;
  KCl/Vit C/Ranitidine/Ca Gluconate/Vit B Complex/Insulin R) read by `list_iv_fluids`/
  `list_iv_additives` (`PRESCRIBER_ROLES`). Picking a fluid in `IvFluidPicker` autofills volume,
  rate and the `IvFluidOrderFields` duration line (`volume/rate`, display-only); common-pair chips
  (`IvAdditiveChips`) add additives with one tap, `IvAdditivePicker` searches the rest or adds a
  custom one (price 0 — only a catalog match prices an additive).
- **Pricing is a deliberate, scoped exception to "doctors never see money."** It is shown only in
  `IvFluidPicker`/`IvAdditivePicker`/the live running total on the ordering screen (catalog data,
  not a patient read) — confirmed with the user over the normal invariant. A catalog fluid books
  one `pharmacy` visit charge at order time (`iv_service::create`, `visit_service::add_charge_in`
  in the same transaction as the IV row) — never at start, never for a plain free-text IV (no
  `fluid_id` ⇒ unpriced, exactly as before). **`IvRecording`/`WardIvOrder` never carry a price
  field** — nurse and doctor mobile reads, and the desktop `IvOrdersCard`, stay money-free like
  every other IV screen; only the one-time charge amount is derived server-side and never re-read.
- **Pause is not a status.** `iv_recordings.status` still only ever moves `ordered → running →
  completed` (or prescriber-only `cancelled`) — pausing sets `paused_at`/`pause_reason` on a
  `running` order without touching `status`, so a paused IV still reads as `running` everywhere
  outside the pause badge. `pause_iv`/`resume_iv` (`nursing_service/orders.rs`, `NURSING_ROLES`,
  ward-scoped via `scope::ensure_admission`) are compare-and-set like `update_iv_status`, which
  now also stamps `started_at`/`completed_at` on its own transitions. `iv_notes` is append-only
  (same trigger pattern as `admission_notes`); `add_iv_note`/`list_iv_notes` are
  `NURSING_NOTE_ROLES`/`NURSING_READ_ROLES`. The vital log on an IV's detail screen is not a new
  table: `iv_vitals` filters the admission's existing `patient_vitals` to the window between the
  order's `started_at` and `completed_at` (or now).
- **Ward-wide, not just per-admission.** `list_ward_iv_orders` (→ `WardIvOrder`: an `IvRecording`
  plus `wardId`/`wardName`/`bedLabel`) is new — the existing `list_active_iv_orders`/
  `get_admission_orders` stay per-admission for the ward detail page. `list_doctor_active_iv_orders`
  mirrors it across a doctor's patients (`doctor_scope::scope`), read-only.
- **UI.** Desktop: `RecordIvDialog` (`features/iv/components/`) gained `IvFluidPicker` and, once a
  fluid is picked, `IvFluidOrderFields` (volume/rate/duration/additives/total); a free-text IV
  keeps the old dosage/frequency fields. `IvOrdersCard` shows volume/rate/additives and a "Paused"
  badge. Flutter: nurse `features/ward/iv_orders_screen.dart` (`/nurse/iv-orders`, card on
  `BedsScreen` when the ward has any) and `iv_order_detail_screen.dart` (timeline, vital log, Add
  Note/Add Vitals — the latter reuses `showVitalsForm` unchanged, since vitals are still recorded
  per-admission, not per-IV); doctor `features/queue/doctor_iv_orders_screen.dart`
  (`DoctorIvCard` on the queue, `/doctor/iv-orders`, read-only detail via `IvOrderDetailScreen(...,
  readOnly: true)`).
- **Not built:** a "Stop" action distinct from Pause and Complete — nurses already cannot set
  `cancelled` (reserved for prescribers, migration 034), so stopping early is Pause (resumable,
  with a reason) or Complete; a catalog editor UI (fluids/additives are seed-only, like the OT/
  blood-bank reference tables elsewhere); Bluetooth/thermal printing of anything new here.

## Shifts

Shift redesign: multiple shifts per day, pause/resume, session-based working hours, action gating
on active session. Migration 032 (v36). Details and diagram: `docs/architecture.md` → Shift lifecycle.

- **Per user.** A shift is one user's working period and cash drawer. Admin, reception, pharmacy and
  accountant (`SHIFT_ROLES`) open their own; doctors and lab never do and follow the newest open
  shift. One open (or paused) shift per user at a time, any number per day.
- **Sessions.** `shift_sessions`: pause ends the running one, resume starts the next, close ends the
  last. Status (open/paused/closed/abandoned) is derived, never stored.
- **Close** needs a station QR/code from the owner (OTP only with `qr_attendance.otp_fallback`) and
  checks them out; an admin closes any shift without one
  (`close_reason = 'forced'` when not theirs). Pause and resume never need an OTP; an admin may
  force either. Shifts older than 12 h are closed by `shift_service::worker` (`'auto'`, no OTP).
- **Worked time** = Σ session minutes (`total_worked_minutes`, `v_user_working_hours` per business
  date). **Late** = minutes after the roster's `start_time` at open, never negative, 0 without one.
- **Money follows the actor's shift:** visits (`create_as`), payments and reversals post to the
  shift of the actor's running session. The day book still reads payments only.
- **Admin browses without shift; money actions require a shift owned by some cashier.** Only admins
  skip `OpenShiftGate` (amber `AdminNoShiftBanner` instead). Reads never needed a shift. In
  `gate::require_active_session`, an admin with no shift of their own gets the cashier's running
  session (`shift_session_repo::cashier_session`: reception first, newest), so their payments,
  stock moves, voids and salary payments post there; nobody running ⇒ `NO_ACTIVE_SHIFT`. The SPA
  asks once per cashier shift before an admin payment (`CashierConfirm.tsx`); `get_cashier_shift`
  also feeds the "Cashier: …" card on `/queue`. A force-paused owner sees "paused by admin …".
- **`/shifts` (admin):** active shifts with live worked time, force pause/resume/close (reason
  required, audited, no OTP; force close takes the last session's count or none), history with
  role, variance, filters and CSV. Code: `shift_service/oversight.rs`,
  `shift_session_repo/oversight.rs`, `src/features/shifts/ShiftsPage.tsx`.

### Shift states and recovery

Stuck open-shift fix: one state predicate, logout pauses, orphaned shifts get a recovery screen.
No schema change. Full diagram and incident notes: `docs/architecture.md` → Shift lifecycle.

```
 none/closed ──open_shift──▶ ACTIVE ──pause | logout | expiry sweep──▶ PAUSED
                               ▲  └────── resume / resume_orphaned ◀────┘
                               │  session gone, not paused
                               └── resume_orphaned ── ORPHANED
 ACTIVE | PAUSED | ORPHANED ──close (cash + QR/code, or admin) / admin close without cash──▶ CLOSED
```

- **`state_of`** (`shift_service/recovery.rs`): open row → `active` (running session) | `paused`
  (`paused_at`) | `orphaned` (neither). `get_current_shift` returns it as `state`; `open_shift`
  refuses any open row with `SHIFT_ALREADY_OPEN` + `data {existing_shift_id, state, opened_at,
  business_date, can_resume, can_close}` (`AppError::WithData`; `ApiError.data` in the SPA).
- **Logout pauses** (`pause_after_logout`, IPC and HTTP logout, after the token is revoked):
  `pause_reason = 'logged_out'`, session ended `paused`, audit `shift.pause` — only once the user
  has no other live sign-in. The 5-min worker pauses running shifts whose owner is signed in
  nowhere (`session_expired`). Nothing is ever auto-closed by this.
- **Recovery** (`recover.rs`, `SHIFT_ROLES`, owner or admin, never on an `active` shift):
  `resume_orphaned_shift(shiftId)`; `close_orphaned_shift` with `closingCashPaise` (normal close,
  OTP unless admin) or without (admin + `adminOverride` + notes → force close). Audit
  `shift.recovered` (starting state), notification `shift_recovered` to every other active admin.
- **SPA.** Login, logout and expiry clear every non-auth query (`resetSessionQueries`): cached
  answers belong to one user. `MainLayout` shows `ShiftRecoveryScreen` for an orphaned own shift;
  `OpenShiftForm` re-reads shifts on `SHIFT_ALREADY_OPEN` instead of only toasting it.

## QR attendance

QR attendance: one-time tokens on reception PC, phone scans, 60s TTL. Replaces OTP for attendance
and shift close. Migration 041 (v45). Flow diagram: `docs/architecture.md` → QR attendance.

- **Station.** `/attendance-qr` (full screen, desk roles) and the `/queue` card show
  `issue_attendance_qr(deviceId)`: a QR (base64 JSON `{type:"bismi_attendance", server, token,
  device_id, issued_at}`) plus the same token as a 6-digit code, with a countdown ring. Refreshes
  every `qr_attendance.refresh_interval_seconds` (45) and at once on SSE `attendance_qr_used`
  (sent only to the issuer). Device id/name per machine in localStorage (`lib/stationDevice.ts`);
  several stations work side by side; a refresh keeps the previous code alive 5 s more.
- **Scan** (`scan_attendance_qr`, all roles): LAN only (`NOT_ON_HOSPITAL_NETWORK`), 5 wrong codes in
  10 min ⇒ `QR_CODE_LOCKED`. The server picks the obvious action (check in, resume); otherwise
  `QR_ACTION_REQUIRED` + `{choices}` without spending the token and the client asks ("Pause or
  check out?"). Shift holders end with Close shift (cash), never a bare check-out (`SHIFT_STILL_OPEN`).
  Every action writes `attendance_events` (append-only; methods `qr_scan|qr_code|otp|admin_override|manual`),
  which feeds worked time (`attendance_service/worked.rs`).
- **Shift close** takes `qrCode` (`CloseShiftProof.tsx`); OTP only while `qr_attendance.otp_fallback`
  (default off) — `shift_close_otps` and the OTP commands stay. Admins need no proof.
- **Admin override.** `request_attendance_override` (one pending per user, admins notified);
  `decide_attendance_override` (admin) runs it with method `admin_override`, audited `attendance.override`.
- **Flutter** `features/attendance/`: `mobile_scanner` scanner (cutout, torch, cancel, camera-denied
  and no-camera states, "Type the code instead"); a QR naming another server asks before switching.
  The controller is `autoStart: false`: `camera_start.dart` asks `Permission.camera` first, then starts it
  (6 s timeout); every failure shows `CameraProblem` with Retry, and "Enter code manually" is always on screen.
- Settings → Attendance: enabled, TTL, refresh, require LAN, OTP fallback, station name.
- Not built: approving overrides on the phone, notification tap → scanner.

## Role matrix (8 roles)

The canonical roles are in `src-tauri/src/auth.rs`. The frontend mirror (route gating only)
is in `src/features/auth/lib/roles.ts`. Never change role definitions casually.

| Role | Sees / can do | Lands on |
| --- | --- | --- |
| admin | Everything: settings, users, audit, backup, shift oversight + close (no OTP)/delete, all deletions/corrections; browses without a shift. Phone: read-only Today + patients | `/` · phone `/admin/today` |
| reception | Front desk (queue, visits, patients), open shift, close shift with a station code, attendance station QR (`/attendance-qr`), add charges, lab ordering (`/labs/order`), IPD admit, emergency trolley, finance reads. No deletes. Phone: lookup, register patients, create visits + tokens (slip printed at the desk) | `/queue` · phone `/reception/today` |
| doctor | Clinical only: doctor desk (own tokens), visits/patients read, consultations, prescriptions, lab orders, IPD read. **No money.** | `/doctor/queue` |
| lab | Lab orders/results/refusals, test catalog, and lab-led patient intake with a billing handoff to reception. **No money.** | `/labs` |
| pharmacy | Pharmacy items, stock movements, low-stock, emergency trolley, own shift (QR close) | `/pharmacy` |
| accountant | Dashboard, invoices, income, expenses, payroll, daily records, reports, own shift (QR close) | `/dashboard` |
| nurse | Phone only, own ward: beds, admitted patients, vitals (plus today's OPD vitals), doctor's orders (read), IV running/complete, nursing notes, call doctor/staff, tasks, attendance. **No money.** | phone `/nurse/beds` |
| cleaner | Phone only: staff tasks (accept/start/complete), notifications, profile. **No clinical data, no money.** | phone `/cleaner/tasks` |

The backend constants are `ADMIN_ONLY`, `DESK_ROLES`, `FINANCE_ROLES`, `CLINICAL_READ_ROLES`,
`PRESCRIBER_ROLES`, `LAB_ROLES`, `LAB_READ_ROLES`, `PHARMACY_ROLES`, `TROLLEY_ROLES`, `SHIFT_ROLES`, `QUEUE_ROLES`, `CONSULT_ROLES`,
`NURSING_ROLES`, `NURSING_READ_ROLES`, `NURSING_NOTE_ROLES`, `CALL_ROLES`, `BLOODBANK_ROLES`,
`BLOOD_VISIT_READ_ROLES`, `BLOOD_REQUEST_ROLES`, `BLOOD_CANCEL_ROLES`, `TRANSFUSION_ROLES`, the `OT_*_ROLES`, the `GYNEC_*_ROLES`, `TASK_CREATE_ROLES`, `DOCUMENT_ROLES` and `ALL_ROLES` (chat uses `ALL_ROLES` + membership checks). Some commands also need a permission on top (`auth/permissions.rs`). The per-command table is in `docs/architecture.md`.

## Code conventions

- **150-line file cap.** Split components or hooks before they pass it. Some older files
  exceed it; split them when you touch them substantially.
- **Money:**
  - Integer paise everywhere: DB, Rust, Zod, form state.
  - Display only through `formatMoney(paise)`, which gives `Rs 1,234.56`.
  - Input only through `MoneyInput` / `ControlledMoneyInput` / `moneyInputOptions()`.
  - Add `.tabular` to numeric columns.
- **Errors:**
  - Rust returns `AppError` (`src-tauri/src/errors.rs`) with a stable `code` string.
  - The frontend shows `toast.error(error.message)` in mutation `onError`.
  - Never swallow an error silently.
- **Data fetching:** `features/<d>/api/*.ts` calls `apiCall(cmd, args, zodSchema)`, and
  `hooks/*.ts` wraps it in `useQuery`/`useMutation`. Mutations invalidate query keys.
- **Forms:**
  - react-hook-form + zodResolver.
  - Label above the field, `gap-1.5`, error `text-sm text-destructive mt-1.5`.
- **UI:**
  - Use shadcn primitives from `shared/components/ui`.
  - Page root via `PageContainer`; page title via `PageHeader`.
  - Empty states via `EmptyState`.
  - Tables via `DataTable`.
  - Loading via `Skeleton`.
- **Styling:**
  - Tailwind v4 tokens (`bg-card`, `text-muted-foreground`, `border`).
  - No hard-coded colours.
  - CSS-only motion (no framer-motion/gsap).
- **Commits:** conventional (`feat(scope):`, `fix(scope):`, `refactor(scope):`, `chore:`),
  one per milestone, on a feature branch.

## Where to find …

| Thing | Path |
| --- | --- |
| `formatMoney`, `formatMonth`, `cn` | `src/shared/lib/utils.ts` |
| Patient picker | `src/shared/components/ui/patient-picker.tsx` |
| Patient registration (search, create form, conflicts) | `src/features/patients/components/registration/`, `hooks/usePatientRegistration.ts`; used by `features/visits/components/NewVisitDialog.tsx` → `reception/components/PatientEntryForm.tsx` |
| Patient rules (conflicts, edit audit, import, history) | `src-tauri/src/services/patient_service/` |
| Patient page tabs | `src/features/patients/components/detail/` |
| Patient summary PDF | `src-tauri/src/services/patient_summary_service.rs` |
| Copyable CNIC / clipboard (works on plain-http LAN) | `src/shared/components/ui/copy-text.tsx`, `src/shared/lib/clipboard.ts` |
| Table CSV export, expandable rows | `DataTable` props `csv`, `renderExpanded` |
| Money input | `src/shared/components/ui/money-input.tsx` |
| Dialog layout, sizes, form-field parts, close guard | `shared/components/ui/dialog.tsx` (+ `dialog-sections.tsx`), `ui/form.tsx`, `shared/hooks/useDirtyGuard.tsx` |
| DataTable | `src/shared/components/data-table/DataTable.tsx` |
| Page header / empty state | `src/shared/components/layout/` |
| PageContainer (page max width: narrow/default/wide/full) | `src/shared/components/layout/PageContainer.tsx` |
| Sidebar collapse (`sidebar.collapsed`, Ctrl/⌘+B) | `src/app/layouts/useSidebarCollapsed.ts` |
| API bridge (`apiCall`, `apiDownload`) | `src/shared/lib/api.ts` |
| PDF builders | `src-tauri/src/reports/pdf.rs` |
| PDF templates / engine | `src-tauri/src/services/pdf_template_service.rs` |
| PDF renderer entry point | `src/shared/lib/pdf.ts` (`renderPdf`) |
| Developer credit injection (settings `branding.*`, exclusions) | `src/shared/lib/pdf.ts` → `renderPdf()` / `generatePdfBytes` + `shared/lib/pdfCredit.ts`; Rust `services/branding_service.rs`, `PdfReport::set_credit`, `ThermalDoc::with_credit`; UI Settings → Branding |
| Lab report fonts (Source Sans 3, OFL) | `src/assets/fonts/source-sans-3/`, loaded by `src/shared/lib/pdfFonts.ts` |
| Lab report template | `src-tauri/src/pdf_builtins/lab_report_a4.json` (generated from `scripts/lab-report-builtin.mjs`) |
| Lab report layout (grouping, page breaks, trend SVG) | `src/shared/lib/labReport/` |
| Lab report print dispatcher | `src/shared/lib/labReport/print.ts` (`generateLabReport`), called by `print-requests/api/printRequestApi.ts` |
| Lab report data merge | `src/features/labs/api/labReportApi.ts`, `labs/lib/lab-report-input.ts` |
| Lab report prior results (`get_lab_history_for_report`) | `lab_service.rs` → `services/lab_history.rs`; SPA `labs/api/labHistoryApi.ts` |
| Lab report trend expansion (trend line, sparkline, prior-dates note) | `labs/lib/lab-report-input.ts`, `shared/lib/labReport/trend.ts`; Rust `report_service/lab_table.rs` |
| Prior results settings | `src/features/settings/components/PriorResultsCard.tsx` |
| Lab report signatory settings | `src/features/settings/components/ReportSignatoryCard.tsx` |
| Template designer | `src/features/settings/PdfTemplateEditorPage.tsx` |
| Engine verification procedure | `docs/pdf-template-verification.md` |
| Auth guard (backend) | `src-tauri/src/auth.rs` → `require_any`, `require_authenticated` |
| Auth guard (frontend) | `src/features/auth/components/RequireAuth.tsx`, `RoleGate.tsx` |
| Route → roles | `src/features/auth/lib/roles.ts` → `rolesForPath` |
| Sidebar groups | `src/app/layouts/sidebar-nav.ts` |
| Shift gate, paused banner | `src/app/layouts/MainLayout.tsx`, `features/shifts/components/PausedShiftBanner.tsx` |
| Shift sessions (`shift_sessions`, `v_user_working_hours`; migration `032_shift_sessions.sql`) | SQL `db/repositories/shift_session_repo.rs` (+ `/work.rs`), `shift_repo.rs` (+ `/lifecycle.rs`) |
| Shift open / pause / resume / close / auto-close / gate | `src-tauri/src/services/shift_service.rs` + `shift_service/` (`open.rs`, `pause.rs`, `close.rs`, `gate.rs`, `late.rs`, `state.rs`, `worker.rs`) |
| ShiftBar, pause dialog, resume button | `src/features/shifts/components/` |
| Shift state predicate, logout pause, recovery (`state_of`, `resume_orphaned_shift`, `close_orphaned_shift`) | `services/shift_service/recovery.rs`, `recover.rs`, `recovery_tests.rs`; SQL `shift_repo/recovery.rs`; UI `features/shifts/components/recovery/` (`ShiftRecoveryScreen`, `AdminCloseWithoutCashDialog`), `api/shiftRecoveryApi.ts`, `hooks/useShiftRecovery.ts` |
| Session-scoped query cache (`resetSessionQueries`) | `src/features/auth/hooks/useAuth.ts`, `providers/AuthProvider.tsx` |
| Admin shift oversight (`/shifts`, force actions, cashier fallback) | `services/shift_service/oversight.rs`, `gate.rs`; UI `src/features/shifts/ShiftsPage.tsx` + `components/oversight/` |
| Attendance shifts table, admin force actions, shift history PDF | `features/attendance/components/ShiftWorkSection.tsx`, `AdminShiftActions.tsx`; Rust `report_service/shift_history.rs` |
| Theme tokens / utilities | `src/styles/globals.css` |
| LAN override | Settings → Server & LAN (`LanAddressCard.tsx`; backend `services/lan_guard.rs`) |
| SSE endpoint (`GET /api/events`, header or `?token=`) | `src-tauri/src/server/sse.rs` |
| Broadcast channel (`EventBus` on `AppState`) | `src-tauri/src/db/mod.rs` (`AppState.events`), `services/events.rs` (`AppEvent`) |
| Notification creation + scheduled delivery | `src-tauri/src/services/notification_worker.rs` (`enqueue_and_broadcast`, `deliver_due`) |
| Notification center / call staff | `services/notification_center_service.rs`; UI `src/features/notifications/components/` |
| EventSource hook | `src/shared/hooks/useNotificationStream.ts` (mounted once in `app/providers.tsx`) |
| Duty rosters (CRUD, bulk assign, week/my/today reads, roster notifications) | `src-tauri/src/services/roster_service.rs` (+ `roster_service/notify.rs`); UI `src/features/roster/` (`/roster`, `/my-roster`) |
| Shift-reminder task (every 15 min, shifts starting in 20–35 min, `duty_rosters.reminder_sent_at`) | `notification_worker::run_shift_reminders` → `roster_service::send_shift_reminders` |
| Lab notifications (new order, report ready, doctor results ready) | `lab_service.rs`: `create_order_for` and `notifying_when_ready` around the status transition; wording, recipients and once-per-order check in `services/lab_notifications.rs` (+ `lab_notifications/doctor.rs`) |
| Ready to Print prescriptions section | `services/print_request_service/ready.rs`, SQL `db/repositories/print_ready_repo.rs`; UI `print-requests/components/PrescriptionsReadySection.tsx` |
| Print request notifications (pending, approved, rejected) | `print_request_service.rs` → `services/lab_notifications.rs`; SPA `print-requests/components/LabReportPrintDialog.tsx` |
| Notification → page, nav badges | `features/notifications/lib/notificationTarget.ts`, `app/layouts/useNavBadges.ts`; Flutter `notification_tile.dart` → `notificationRoute` |
| De-duplicating enqueue (`payload.mergeKey`, 10-min window) | `notification_worker::enqueue_or_merge` |
| Emergency trolley (items, batches, restock, consume, dispose, activity) | `src-tauri/src/services/trolley_service.rs` (+ `trolley_service/`); SQL `db/repositories/trolley_*_repo.rs`; UI `src/features/pharmacy/trolley/` (`/pharmacy/trolley`, `/pharmacy/trolley/activity`) |
| Night pharmacy cycle (open, close, dispense, discard, worker, discrepancy, PDF) | `src-tauri/src/services/night_pharmacy_service.rs` (+ `night_pharmacy_service/`: `open.rs`, `close.rs`, `dispense.rs`, `discard.rs`, `schedule.rs`, `worker.rs`, `report.rs`); SQL `db/repositories/night_*_repo.rs` |
| Night pharmacy UI (`/pharmacy/night`, `/pharmacy/night/cycles`), schedule banner | `src/features/pharmacy/night/`; banner on `PharmacyPage`; items + hours in `settings/components/NightPharmacySettingsTab.tsx` |
| Trolley settings + seed button, owner status card | `settings/components/TrolleySettingsCard.tsx`; `pharmacy/trolley/components/TrolleyStatusCard.tsx` on `/owner` |
| Payments ledger (record, reverse, void, summaries) | `src-tauri/src/services/payment_service.rs`; SQL in `db/repositories/payment_repo.rs` |
| Raast QR payload + PNG | `src-tauri/src/services/raast_qr.rs` |
| Patient billing page, bulk/split collect, statement | `src/features/patient-billing/`; `src-tauri/src/services/patient_billing_service.rs` (+ `collect.rs`, `statement.rs`, `statement_data.rs`); SQL `db/repositories/patient_billing_repo.rs`; pdfme layout `src/shared/lib/statement/`, template `scripts/statement-builtin.mjs` |
| Collect / void / history UI, `/payments` page | `visits/components/CollectPaymentDialog.tsx`; `src/features/payments/` |
| Finance settings (Raast, wallets, reference rule) | `src/features/settings/components/FinanceSettingsTab.tsx` |
| Offline strip (NETWORK_ERROR → banner, auto-retry 10s) | `shared/lib/queryClient.ts` + `connectivity.ts`; UI `features/connect/components/OfflineBanner.tsx` mounted in `app/AppShell.tsx` |
| IV pharmacy slip (data, 80mm PDF, ESC/POS, code) | `src-tauri/src/services/reports/pdf/iv_slip.rs` (+ `iv_slip_print.rs`); template `scripts/iv-slip-builtin.mjs`; UI `features/iv/components/IvOrdersCard.tsx`, `PrintIvSlipButton.tsx`, `api/ivSlipApi.ts` |
| IV fluid/additive catalog, pause/resume, notes, vital log | `src-tauri/src/services/iv_service.rs`, `services/nursing_service/orders.rs`; SQL `db/repositories/iv_repo.rs`; UI `src/features/iv/components/` (`IvFluidPicker`, `IvAdditivePicker`, `IvFluidOrderFields`); Flutter `flutter-app/lib/features/ward/iv_orders_screen.dart`, `iv_order_detail_screen.dart`, `flutter-app/lib/features/queue/doctor_iv_orders_screen.dart` |
| Prescription A4 (data, layout, dispatch) | `services/prescription_print.rs`; `src/shared/lib/prescription/` (`expand.ts`, `table.ts`, `print.ts`); template `scripts/prescription-builtin.mjs` |
| Flutter doctor flow (queue, consult, prescription, labs, IV, history) | `flutter-app/lib/features/queue/` and `flutter-app/lib/features/consult/` |
| Flutter lab flow (queue, result entry, completed) | `flutter-app/lib/features/lab/` |
| Flutter print approvals | `flutter-app/lib/features/print_approvals/` |
| Flutter attendance (check-in, End Shift) | `flutter-app/lib/features/attendance/` |
| Flutter notification center, ringer, listener | `flutter-app/lib/features/notifications/` |
| Flutter patient lookup, call sheet | `flutter-app/lib/features/patients/`, `flutter-app/lib/features/call_staff/` |
| Admin/reception phone Today, appointments | `services/today_service.rs`, SQL `db/repositories/today_repo.rs` (+ `/appointments.rs`); Flutter `features/today/`, `features/patients/desk_*.dart` |
| Lab ordering screen + grouped test list | `src/features/labs/OrderLabTestsPage.tsx`, `components/order-page/`, `components/test-browser/`; Flutter `features/lab_catalog/` |
| OPD vitals (record, queue, prescription line, advised tests, mandatory-completion gate, shared thresholds) | `services/opd_vitals_service.rs` (+ `print.rs`), `consultation_service.rs::assert_vitals_present_or_waived`, `settings_service::{opd_vitals_required,vitals_waiver_roles,vitals_thresholds}`; SQL `db/repositories/opd_vitals_repo.rs`; desktop `src/features/opd-vitals/` (`RecordVitalsDialog.tsx`, `VitalsWaiverDialog.tsx`, `lib/vitalsBadges.ts`), `settings/components/{PrescriptionPrintCard,OpdVitalsSettingsCard}.tsx`; Flutter `features/opd_vitals/` (`opd_vitals_rules.dart::vitalsBadges` — the same thresholds), `features/consult/action_bar.dart` + `consult_editor.dart` |
| Walk-in lab (dialog, reporting time, 80mm receipt, ESC/POS) | `src-tauri/src/services/walkin_lab_service.rs` (+ `walkin_lab_service/`: `turnaround.rs`, `receipt.rs`, `receipt_print.rs`); SQL `db/repositories/walkin_lab_repo.rs`; UI `src/features/walkin-lab/`; pdfme `scripts/walkin-lab-receipt-builtin.mjs` |
| Home visits (schedule dialog, no-token rule, doctor/nurse shared screen, defaults) | `src-tauri/src/services/home_visit_service.rs`, `services/nurse_duty_service.rs::require_assigned`, `settings_service::home_visit_defaults`; SQL `db/repositories/nurse_duty_repo.rs`; UI `src/features/home-visits/`, `src/features/queue/QueuePage.tsx`; Flutter `flutter-app/lib/features/home_visit/`, `features/ward/home_visit_banner.dart` |
| Flutter profile | `flutter-app/lib/features/profile/` |
| Nursing (ward scope, vitals, notes, IV status) | `src-tauri/src/services/nursing_service.rs` (+ `nursing_service/`); SQL `db/repositories/nursing_repo.rs`, `nursing_orders_repo.rs`; desktop `src/features/nursing/` |
| Flutter nurse flow (beds, patients, admission tabs, vitals form) | `flutter-app/lib/features/ward/` |
| Nurse ward on staff, nurse login link | `staff/components/StaffWardField.tsx`; `users/components/StaffLinkSelect.tsx`; `user_service::ensure_nurse_ward` |
| Flutter routes and bottom nav per role | `flutter-app/lib/app/shell_routes.dart` |
| Blood bank (matrix, cross-match, issue, transfusion, PDFs, worker) | `src-tauri/src/services/bloodbank_service.rs` (+ `bloodbank_service/`); SQL `db/repositories/blood_unit_repo.rs`, `blood_request_repo.rs`, `cross_match_repo.rs`; UI `src/features/bloodbank/`; Flutter `features/ward/blood_tab.dart` |
| OT (rooms, booking, checklist, notes, sign, rounds, PDFs) | `src-tauri/src/services/ot_service.rs` (+ `ot_service/`); SQL `db/repositories/ot_repo.rs`, `ot_checklist_repo.rs`, `ot_extra_repo.rs`; UI `src/features/ot/`; Flutter `features/ward/surgery_tab.dart` |
| Gynec / OB (pregnancy, ANC, ultrasound, images, delivery, drug advice, US PDF) | `src-tauri/src/services/gynec_service.rs` (+ `gynec_service/`: `access.rs`, `dates.rs`, `ultrasound.rs`, `images.rs`, `delivery.rs`, `drugs.rs`, `prescription.rs`, `biometry.rs`, `print.rs`); SQL `db/repositories/gynec_repo.rs`, `ultrasound_repo.rs`; UI `src/features/gynec/`; Flutter `features/gynec/` |
| Staff tasks (accept race, targets, notifications, expiry worker) | `src-tauri/src/services/task_service.rs` (+ `task_service/`); SQL `db/repositories/task_repo.rs` (+ `task_repo/`); UI `src/features/tasks/`; Flutter `flutter-app/lib/features/tasks/` |
| Chat (groups, membership rule, edit/delete windows, SSE events) | `src-tauri/src/services/chat_service.rs` (+ `chat_service/`); SQL `db/repositories/chat_repo.rs` (+ `chat_repo/groups.rs`); UI `src/features/chat/`; Flutter `flutter-app/lib/features/chat/`, `features/notifications/chat_notifications.dart` |
| Documents library (save, list, download, money filter, backup copy) | `src-tauri/src/services/document_service.rs` (+ `document_service/kinds.rs`); SQL `db/repositories/document_repo.rs`; REST `server/document_routes.rs`; SPA `shared/lib/documents.ts`, `src/features/documents/`; Flutter `flutter-app/lib/features/documents/` |
| QR attendance (station, scan, overrides, worked time) | `services/qr_attendance_service.rs` (+ `qr_attendance_service/`), `attendance_service/worked.rs`; SQL `db/repositories/qr_attendance_repo.rs`, `attendance_event_repo.rs`, `attendance_override_repo.rs`; UI `src/features/attendance/components/qr/`, `AttendanceQrPage.tsx`, `shifts/components/CloseShiftProof.tsx`; Flutter `features/attendance/` |
| Permissions layer (catalogue, grants, role defaults, audit, command table) | `src-tauri/src/services/permission_service.rs` (+ `permission_service/admin.rs`), `src-tauri/src/auth/permissions.rs`, SQL `db/repositories/permission_repo.rs` (+ `/audit.rs`); UI `src/features/permissions/` (Settings → Permissions, `RequirePermission`, `usePermission`); Flutter `flutter-app/lib/features/permissions/` |
| Flutter sign-in / server address | `flutter-app/lib/features/auth/`, `features/connect/` |

## Common pitfalls

1. **Leaking money to doctor/lab.** Services must redact billing fields for these roles.
   Never add amounts to clinical or lab screens or DTOs.
2. **Floats for money.** `Number(rupees)` must go through `paiseFromRupees` → `Math.round`.
   Never store rupees.
3. **Adding a route without gating it.** Every new path needs a `rolesForPath` entry, a
   `sidebar-nav.ts` item with the matching roles, and a `require_any` check in the service.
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
11. **Doctor consult pre-fills doctor from auth — never re-ask. Follow-up is optional.**
    The doctor comes from the token / `useAuth().user.doctorId`; patient details and reception
    notes are read-only in `ConsultPatientBlock`. `PrescriptionDialog` shows complaints/diagnosis/
    advice/follow-up read-only from the consultation when one exists. Follow-up uses
    `FollowUpField` (unchecked ⇒ `null`); dates use `shared/components/ui/date-picker.tsx`, not
    `<input type="date">`. Form dialogs use `useGuardedClose` (no overlay close, dirty Esc confirm).
12. **LAN override in `settings.lan_override_ip` takes precedence over auto-detect.**
    `lan_guard` admits the /24 of the override when set (private IPv4 only), else the detected
    address, else loopback only (fail closed; an invalid stored override also fails closed).
    Saving it applies on the next request. Public `GET /api/auth/status` returns exactly
    `{"ok":true}` — never add fields; session status is LAN-only `GET /api/auth/session`.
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
15. **The Flutter app is a separate codebase — Rust backend and React app are unchanged.
    Flutter talks to the same Axum endpoints.** Do not add phone-only routes or fork the SPA for
    it. `isAndroidApp()` branches in React and `pdf_viewer.rs` / `native_notifications.rs` in
    Rust are leftovers of the earlier Android app.

16. **staff_call uses flutter_callkit_incoming, everything else uses flutter_local_notifications —
    do not mix channels.**

17. **No `#[serde(alias = "snake_case")]` on HTTP inputs.** `dispatch::with_aliases` already sends
    both spellings; an alias makes the field a duplicate and every HTTP call fails.

18. **Lab completion and new-order notifications are enqueued in `lab_service` at status
    flip/create, not from a UI action.** Reception hears once per order, only when it is completed,
    every test has a result or a refusal, and at least one has a result. The actor is never
    notified. They run after the commit and only log failures: an error would make the client order
    or complete twice. Completing stays an explicit tap; results are autosaved, so flipping the
    status on the last one would announce half-typed values. Payload keys are snake_case.

19. **Lab report PDF uses Source Sans 3 bundled font, no hospital header (letterhead is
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

22. **Raast QR requires bank verification — test with bank app before enabling.** Banks differ on
    tag 26 vs 27 and the sub-tags. No bank is contacted: staff record the payment only after seeing
    success on the patient's phone. Never mark Raast paid automatically.

23. **Patient conflicts (CNIC vs phone different owners) MUST be resolved by reception — never
    auto-merge.** Not even with `allowSharedPhone`. Never create a patient outside
    `patient_service::{create_from_desk, register_in, register_for_lab, import}`;
    `create_or_find` is test-only because it reuses a phone's owner without asking.

24. **Cycle must have open status to dispense — check before every dispense action.** Every night
    dispense goes through `dispense::dispensing_cycle` (open cycle, and the night window unless the
    cycle was forced). Do not add a night stock path that skips it.

25. **Money/inventory actions require active session — use require_active_session() helper.**
    `shift_service::require_active_session(user_id)` / `require_active_session_named(username)`
    returns `SHIFT_PAUSED` or `NO_ACTIVE_SHIFT`. Call it in every new money or stock write; never in
    a read. Never post money to `shift_repo::any_open` (someone else's drawer) — use the actor's shift.

26. **Pause does NOT require OTP — only final close does.** Each close needs a fresh station QR/code
    (or OTP while the fallback is on), also for a second shift the same day. Admins close, pause and resume anyone's shift without one.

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

28. **Blood compatibility matrix is a hard safety requirement — any change needs unit tests passing.**
    `compat_tests.rs` covers every recipient × donor × component. Never check compatibility only in the UI.

29. **Pregnancy-unsafe drug warnings are advisory, not blocking — doctors can override, but the
    prescription PDF prints the warning.** Never make `check_drug*` refuse a prescription, and keep
    `drugs.rs` the only place a category becomes a severity.

30. **Ready to Print derives prescriptions; visits with no labs count as "all labs done".**
    `list_ready_prescriptions` (`print_ready_repo`, last 3 business days) lists visits with a
    prescription, a finished consult (consultation `completed_at`, token `done` or visit
    `completed`), no lab order still `ordered`/`in_progress`, and no live prescription print
    request. Never require a lab order to exist. Reception's "Print Prescription" is a plain
    `request_print` (no approval), which takes the visit off the list. The doctor's "Send Rx"
    still releases one at once, labs pending or not.

31. **Report ready also tells the visit's doctor** (`lab_notifications/doctor.rs`, kind
    `lab_result_ready_for_doctor`, payload `visit_id`, `lab_order_id`, `patient_id`): logins whose
    `users.doctor_id` is the visit's doctor, once per order, never the actor. Lab orders have no
    `requested_by`; the visit's doctor is the orderer. Desktop opens `/visits/{id}` (Labs card),
    Flutter `/doctor/patient/{id}?tab=labs`.

32. **accept_task MUST be a single UPDATE with WHERE status='open' — never SELECT then UPDATE.**
    Eligibility and expiry live in the same statement (`task_repo::accept`); a lost race is read
    back only to word the error. `task_service/tests.rs` races two threads on one task.

33. **Frontend shift gate and backend open_shift validation must use the same state predicates.
    Mismatch = stuck users.** Both go through `shift_service::state_of` / `open_for_user`; the
    gate reads `ShiftContext.state`, never its own guess. Client caches are per user too: never
    render a query answer cached under a previous login (`resetSessionQueries`).

34. **Logout must pause the shift, not leave it dangling.** `pause_after_logout` on every logout
    path (skipped while another sign-in of that user is live); expiry is the worker's
    `session_expired` sweep. A dangling running session also lets the admin cashier fallback post
    money into a drawer nobody is at.

35. **QR token consumption must be atomic UPDATE with WHERE used_at IS NULL AND expires_at > now —
    never SELECT then UPDATE.** `qr_attendance_repo::consume` spends it inside the action's
    transaction; a failed action rolls the spend back. Never keep a token past its 60s TTL, and
    always announce `attendance_qr_used` after commit so the station shows a fresh code.

36. **Permissions are additive — never remove require_role() checks. Both role AND permission must
    pass.** Never swap a `require_any` for a permission check; add the permission next to it with
    `auth::require_with` and an entry in `auth::permissions::permission_for` (plus its role defaults).

37. **Admin implicitly has all permissions — never add explicit grants to admin users.** The service
    refuses them (`ADMIN_IMPLICIT`), and the admin role's defaults cannot be revoked.

38. **Changing role defaults is destructive. Always confirm twice in UI.** A role default change hits
    every login of that profile at once; use user overrides for one person.

39. **Credit is injected at render time — do not add credit fields to individual template JSON files.**
    pdfme: `withDeveloperCredit` after layout; Rust: `PdfReport::set_credit` / `ThermalDoc::with_credit`.
    The text comes only from `branding_service::format_credit` (the Settings preview mirrors it).

40. **Cross-match, transfusion, blood issue slip, and safety checklist deliberately exclude the credit —
    keep them clean for legal/clinical review.** `branding_service::EXCLUDED_KINDS`; their Rust builders
    call `set_credit(None)` or never add it.

41. **The Bismi seed refuses to run if any users/doctors/wards exist.** (`SEED_REFUSED`: also any
    staff, or a second user.) To re-seed, delete the database file and reinstall, or add records
    manually in Settings. The data lives only in `seed_service/data.rs`; tests use `test_data_*` names.

42. **QR scanner needs explicit permission request before controller.start() — silent failures show as
    infinite spinner.** Keep `autoStart: false` and `startCamera` (permission, then start, with a timeout); never
    re-request the permission on app resume (closing the dialog resumes the app), only re-check its status.

43. **Registration must be online — no offline queue for token numbering.** Token numbers come from the server
    so every reception device shares one sequence. A phone that cannot reach the server refuses to register a
    patient or create a visit; never add an offline queue or a client-side token guess.

44. **Share accrues on charge creation date, not payment date. Doctors see earnings the day they saw the patient.**
    Dated by the visit's shift business date; voided charges and cancelled visits never accrue. Never price a past day
    with today's rate — read `share_rates` for that day.

45. **patient_vitals requires either admission_id or visit_id — never both null.** A CHECK refuses it. Admission
    reads filter by `admission_id`, OPD reads by `visit_id`; the prescription prints only this visit's vitals.

46. **If minimize_to_tray is ON, window close does NOT quit the app — server keeps running. This is
    intentional for hospital use.** Only tray → Quit Bismi exits. Keep the tray icon and the
    `CloseRequested` handler together: hiding without a tray leaves no way back.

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

## Known limitations

- The visit packet still uses the Rust builder (old layout). Reception's individual lab report
  prints use the new pdfme template. This inconsistency is expected until packet rebuild is
  scheduled. The Rust table has no Unit column, so its reference carries the unit.

## Known tech debt

- **Infinix/Tecno XOS freezes backgrounded apps** ("Hiber" kills sockets despite a foreground
  service and battery exemption), so plan phone notifications for it
  (`docs/mobile-setup.md` → Known device behaviour).
- **Dormant phone code** from the earlier Android app remains in Rust and React
  (`docs/architecture.md` → Flutter mobile client).
- **Two notification systems coexist.** Token-arrival alerts still use `doctor_notifications`
  and do not go through `enqueue_and_broadcast`. A short unify pass should move them onto
  `notification_queue`.
- **SSE token in the URL** (`GET /api/events?token=`) is acceptable LAN-only; revisit before
  the server is ever exposed to a shared network (see `docs/architecture.md` → LAN trust).
- **Workers live in the Axum runtime.** `deliver_due` and the shift-reminder task only run when
  the LAN server is enabled (`server.enabled`).

## Session handoff

Last completed: **Session 1, Group 0** plus a dev-loader fix — commits `1aedb71`,
`e0bdb57`, `dba42d0`, `8fb11e0`, `a6516e7`, `0f4011b` on `feat/role-panels-pwa`
(nothing pushed). Next: **Session 1, Group 1**, only if explicitly requested — this
session stops at the Group 0 boundary.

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

### Defaults and traps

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
`cargo clippy --all-targets -- -D warnings` all pass; frontend checks re-run clean at
`0f4011b` (no Rust changes).
