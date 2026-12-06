# Acceptance findings — Bismi Complex Hospital HMS

Run: 2026-12-06, Session 1 (in progress). Desktop: Windows 11, built-in browser at 1366×768.
No phone was used: everything was tested through the same HTTP API the phone uses, or the SPA.

**Environment.** Real DB backed up to `%APPDATA%/bismi-complex-hospital/backup-before-acceptance-2026-12-06.db`
(integrity ok; 3 visits, 0 payments, 1 patient, 4 users, schema v38). All tests run on a scratch copy
(launch config `tauri-dev-scratch`, APPDATA override). The real DB was not opened.

## Findings

| ID | Sev | Phase | Scenario | Expected | Actual | Status |
|----|-----|-------|----------|----------|--------|--------|
| F-1 | P2 | 1.11 | Token slip 80mm | CNIC/phone printed in full | Last character replaced by "." (`42101-1234567-.`, `0300-123456.`) on right-aligned rows. Float rounding in `truncate_to_width` | **Fixed** — tolerance in `pdf_thermal.rs` + test `right_aligned_values_that_fit_are_never_cut` (fails without the fix). Re-test: slip prints `42101-1234567-1` / `0300-1234567` |
| F-2 | P2 | 1.16 | Visit invoiced while still in queue | Refused | Reception could complete (invoice) a visit whose token was waiting; doctor then could not order labs (`INVOICE_ALREADY_ISSUED`), visit cannot reopen | **Fixed** (096bffd) — `VISIT_IN_QUEUE` guard + test. Live re-test: waiting and in-consult visits refused, done visit completes |
| F-3 | P2 | 1.16 | Shift close at handover | Receptionist can hand over and close | Close (and admin force-close) refused while any visit opened on the shift is still open (`SHIFT_HAS_OPEN_VISITS`) | **Workaround accepted by hospital (2026-12-06)**: pause shift at handover (payments then follow the next cashier's shift), close once the queue is done. Train reception on this |
| F-4 | P2 | 1.1 | Doctor fee | Fee applied or prefilled | `doctors.default_fee_paise` is printed on the token but never charged or prefilled; reception types it every time (revenue-leak risk) | Open |
| F-5 | P3 | 1.6 | Add charge dialog | — | Payment defaults to "Paid now · Cash"; a hurried click records cash received | Open |
| F-6 | P3 | 1.7 | Raast QR | Name upper-case | Merchant name sent as typed ("Bismi Complex Hospital"). Valid EMVCo; bank test still required | Note |
| F-7 | P3 | 1.16 | Wrong OTP on close | OTP error | Open-visit check runs before OTP check, so a wrong OTP gets the open-visits message | Open |
| F-8 | P2 | 1.13 | A4 invoice visit time | Local time | `Visit: #4 · 2026-12-06 12:15:04` was UTC (visit at 17:15). Same raw UTC on the Rust prescription and lab-report sections and lab order lines | **Fixed** — `report_service/labels.rs::local_stamp` + test. Re-test: `Visit: #4 · 2026-12-06 17:15`, `Prescription 1 · … 19:48` |
| F-9 | P3 | 1.13 | A4 invoice categories | Words | Raw codes `doctor_fee`, `lab` | **Fixed** — `category_label`. Re-test: "Doctor fee", "Lab" |
| F-10 | P3 | 1.12 | 80mm receipt profile | Tests listed under profile | Profile is one correct Rs 1,200 line; its tests are not listed | Open (billing correct) |
| F-11 | P2 | 2.4 | Default prescription print | Letterhead-ready, doctor signature + PMDC | Default engine is the Rust builder: prints hospital header (letterhead is pre-printed), invoice-style "Prepared/Checked/Approved by" lines, no signature/PMDC, no generic names. The premium `prescription_a4` template exists but is off until flipped in Settings → Templates | Open — **go-live step**: compare and flip `prescription_a4` to pdfme |
| F-12 | P3 | 2.8 | Doctor lookup, blank query | Patients this doctor consulted | Lists patients merely queued for the doctor (Walk-in, Fatima); `lastDoctorName` is null | Open |
| F-13 | P3 | 2.3 | Consult stamps | One time base | `completedAt` is local time, `createdAt` UTC in the same record (known, documented for lab) | Note |
| F-14 | **P1** | 3.5 | Refuse a test ordered through a profile (CBC, LFT…) | Refusal saved | `lab_repo::charge_id_for_item` read the NULL `charge_id` of profile tests as an integer → database error on **every** profile-test refusal, on any visit | **Fixed** — `Option<i64>` read; test `a_profile_test_on_an_invoiced_visit_can_still_be_refused` failed with `InvalidColumnType(charge_id, Null)` before the fix. Live re-test: PLT refused "Sample clotted" |
| F-15 | P2 | 3.5 | Refuse a test after reception issued the invoice | Refusal saved (results are) | Refused with `INVOICE_ALREADY_ISSUED` even when no money would move; lab left a blank test, reception never told "ready" | **Fixed** — freeze applies only when an unpaid charge must be voided; the two finance tests (standalone unpaid test on invoiced visit / finalized day still refused) pass unchanged. Live: refusal saved, no charge voided, reception got "Lab report ready" |
| F-16 | P2 | 3.4 | Child reference ranges | Paediatric ranges for an 8-year-old | Catalogue has only adult male/female ranges; Ali Raza (8) would be flagged against Hb 13–17 | Open — **go-live config**: lab adds age-banded ranges in the test catalogue |
| F-17 | P2 | 3.9 | Lab results in the visit packet (Rust builder) | LOW/HIGH flags | Rust lab table prints no flags (Hb 12.4 vs 13–17, PLT 480,000, WBC 12,500 unflagged), shows header, no pathologist. Reception's individual report (pdfme, the hospital's setting) is correct | **Fixed** (Phase 7) — `lab_table::flag_of` appends LOW/HIGH to the result + test. Live: packet prints `12.4 LOW`, `480000 HIGH`, `12500 HIGH`. Header/pathologist unchanged (packet layout is a known limitation) |
| F-18 | P2 | 3.6 | Complete a lab order with blank tests | Refused or warned | Server completes an order with no results at all (phone re-reads first; the API does not check) | Open |
| F-19 | P2 | 5.8 | User management audit | Create / reset / deactivate audited | No audit rows for any account change | **Fixed** — `user_service/audit.rs` (`user.create/update/deactivate/password_reset`) + test. Live: "Reset the password of lab1 (lab)" by admin_test |
| F-20 | P2 | 5.11 | Shift close report times | Local time | Opened/Closed printed in UTC (12:23 for a 17:23 open) | **Fixed** — same `local_stamp`. Live: 17:23 / 20:10 |
| F-21 | P2 | 5.11 | Money on a token-cancelled visit | Refund prompt or visible balance | Cancelling the token cancels the visit; a Rs 100 part-payment stays in the ledger and day book but the patient's billing page shows billed 0 / paid 0, and nothing prompts a refund | Open — workaround: reverse the payment from /payments when the patient should get it back |
| F-22 | P3 | 5.4 | Expense recorded by an admin without a shift | Linked to the drawer it was paid from | Saved with `shiftId: null`, so no drawer's expected cash includes it | Open |
| F-23 | — | 5.1 | Admin banner wording | — | Withdrawn: with a cashier running the banner says "payments you take go to Recep One's shift"; "disabled" only shows when nobody is running, which is true | Not a bug |
| F-24 | P3 | 5.11 | Shift close report summary | — | "Revenue Rs 0" next to Rs 700 cash collected (revenue counts only visits created on that shift) | Open |
| F-25 | P3 | 3.5 | Refused test inside a profile | — | Bundle price stays; reception decides any refund | Note (by design) |
| F-26 | **P1** | 6.12 | Shift business date | Only today (or last night) | Any unfinalized date could be chosen when opening a shift (accepted 2026-11-01 and 2026-12-07), so every payment of that shift landed in another day's book | **Fixed** — `shift_service::open_for_signed_in` allows today or yesterday (night shift after midnight), `SHIFT_DATE_OUT_OF_RANGE` otherwise; desk and Tauri both use it; `open` is now test-only + test. Live: 12-07 and 11-01 refused, 12-05 accepted |
| F-27 | P2 | 6.10 | Timezone | Settings timezone used | `hospital.timezone` is saved but never read; every date follows the Windows clock and timezone | Open — **go-live check**: Windows must be on Pakistan Standard Time with automatic time |
| F-28 | P3 | 6.11 | Patient list | Paged | `list_patients` returns every patient (215 KB at 521); fine now, grows with the hospital | Open |

## Scenario results (Phase 0–1)

- 0.1–0.4 backup, scratch DB, 7 test users (nurse without staff link correctly refused), 5 patients: PASS
- 0.5 reception no shift → full gate: PASS. Admin banner, phone, A4: not yet checked
- 1.1 register + token: PASS (needs doctor on duty — doctor/admin sets it). Fee: F-4. Slip: F-1
- 1.2 CNIC search with/without dashes, partial, phone partial, +92: PASS
- 1.3 walk-in needs reason; record shows "No CNIC: <reason>": PASS
- 1.4 shared phone → `PHONE_IN_USE`, then created with note: PASS. 1.5 / 1.9 → `PATIENT_EXISTS`: PASS. CNIC+phone of two people → `PATIENT_CONFLICT`: PASS
- 1.6 partial 200 of 500 → partial, balance 300; overpay / zero refused: PASS
- 1.7 Raast QR: CRC verified, amount `300.00`, 586, PK; QR only when Raast enabled with full merchant; reference required: PASS (F-6). Phone-confirm checkbox not yet checked in UI
- 1.8 split 400 cash + 600 card → two rows; mismatch and wrong-patient refused: PASS. Day book 1,000 + 1,500 = 2,500: PASS
- 1.10 skip/unskip/cancel (reason required); call/done are doctor-only by design; cross-doctor refused: PASS
- 1.12 / 1.13 receipts refused until invoice issued, then 80mm and A4 for visit 4 (consultation 500 cash+Raast, CBC 1,200 split cash 700 + card 500): totals and method lines correct, PAID IN FULL: PASS after F-8/F-9 (F-10 open)
- 1.14 second receptionist opens own shift; payment posts to their shift: PASS
- 1.15 pause blocks single/bulk/paid-now/new visit, reads allowed, resume without OTP: PASS
- 1.16 close: OTP required, self-issue refused, other cashier refused: PASS; full close blocked by F-3
- 1.17 late open → `lateMinutes` 23, visible on admin active shifts: PASS
- 6.9 (unplanned real power loss mid-session): scratch DB integrity ok, no data lost, pause/resume sessions consistent, sessions still valid after restart: PASS

## Scenario results (Phase 2 — API level, same endpoints as the phone; no phone used)

- 2.1 / 2.2 queue lists in token order; call → `in_consult` visible to reception at once (phone 10s poll not observed): PASS (API)
- 2.3 consult T-001: draft → prescription (3 medicines) → CBC profile → complete; token `done`; CBC billed as one Rs 1,200 line; no price fields in the doctor's responses: PASS
- 2.4 phone never downloads PDFs (by design, CLAUDE.md); prescription printed via doctor print request → reception: PASS for data, layout F-11
- 2.5 IV order (NS 500ml + KCl 10mEq, 100ml/hr): visible to reception; slip refused for doctor, printed for reception with no prices and a verification code: PASS
- 2.8 lookup by CNIC, partial phone, blank; record/history/Rx/labs read-only with no money; doctor edit refused: PASS (F-12)
- 2.9 reception call → plain `staff_call` to both receptionists; Emergency → `staff_call_urgent` to all 10 users; 4th call in a minute → `RATE_LIMITED`: PASS (API). Ring/sound not verified (no phone)
- 2.6, 2.7 offline, 2.10 background, 2.11 force-kill: **NOT TESTED — need a real phone**
- Extra: lab result entry still works after the visit is invoiced; HGB used the male range 13–17: PASS
- Day book after Phases 1–2: opening 1,500 (two shifts) + income 3,500 = closing 5,000; by method cash 2,100 / card 1,100 / Raast 300, matches every payment by hand: PASS

## Scenario results (Session 2 — Phases 3–5)

- 3.1 lab queue: patient, doctor, token, no prices: PASS. 3.2 new order → `lab_order_new` to lab: PASS (phone banner not observed)
- 3.3 HGB 10.2 / RBC 4.0 / HCT 30 → MCV 75.0, MCH 25.5, MCHC 34.0 exactly; hand-editing a calculated test refused: PASS
- 3.4 male Hb 13–17, female Fatima 12–15: PASS; child: F-16
- 3.5 refusal needs a reason: PASS after F-14/F-15
- 3.6 reception notified once every test has a result or refusal: PASS (F-18)
- 3.7 / 3.8 print request → lab notified; no PDF before approval; approve → printable; reject needs ≥5-char reason, shown to reception in status and notification: PASS
- 3.9 pdfme lab report: 55 mm blank top, no header, LOW blue / HIGH red, "(calc)", refused shown as "Refused: Sample clotted", Page 1 of 1: PASS. Pathologist name/PMDC empty (not set in the real DB either) — go-live config
- 3.10 trend: only same patient, completed, refused excluded; "Previous: 10.2" etc.: PASS
- 3.11 external lab routing: **missing — out of scope** (no external dispatch on the server)
- 4.1 nurse sees only Ward A; A1 occupied: PASS. 4.2 vitals saved, impossible values and empty form refused, last-vitals updates: PASS (colours are phone UI)
- 4.3 IV ordered → running → completed; skipping, cancelling, editing refused; desktop sees status: PASS
- 4.4 notes append-only (even direct SQL UPDATE/DELETE refused by triggers): PASS
- 4.5 Call Doctor → `staff_call_urgent` to the admitting doctor: PASS (ring not verified)
- 4.6 every Ward B read/write and a Ward B IV refused (`This ward is not assigned to you`): PASS — no cross-ward leak
- 4.7 34 money/patient-wide commands + 6 download routes refused for nurse; same sweep for doctor and lab: no money anywhere: PASS
- 5.1 admin: amber banner, reads work; admin payment posts to the running cashier's shift (by design), refused with `NO_ACTIVE_SHIFT` when no cashier runs: PASS (F-23)
- 5.2 /shifts: active list, late 23 min, variance −50: PASS
- 5.3 force close: reason required, no OTP, expected cash 2,600 correct, audited `shift.force_close`: PASS
- 1.16 (finished here) OTP close: wrong/used code refused, variance −50 stored: PASS
- 5.4 day book: 1,500 + 3,700 = 5,200 → finalize → payments and new shifts refused on the finalized day → reopen (reason required) → late expense 300 → 4,900 → re-finalize refused while a shift is open, then finalized; reopen reason and times kept: PASS
- 5.5 backup: file created, integrity ok, all rows: PASS. 5.6 restore: later patient gone, safety backup holds it, audited: PASS
- 5.7 audit: shift, force close, invoice, day finalize/reopen, backup, restore, templates present: PASS after F-19
- 5.8 duplicate doctor link refused; reset kills sessions + old password; deactivate blocks login; self-deactivate refused: PASS after F-19
- 5.9 name change shows on A4, receipt, token; reverts; reception refused; blank refused: PASS
- 5.10 template save → printed change → reset to built-in, audited; reception refused: PASS (API; designer canvas not opened)
- 5.11 day book, shift close (after F-20), doctor performance — all figures checked by hand: PASS (F-24)

## Scenario results (Session 3 — Phase 6, this PC only)

- 6.1 SPA and login over the LAN address `192.168.100.5:3777`: PASS (same PC, not a second PC)
- 6.2 simulated with the LAN override pointed at another subnet: login, API with a valid token and SSE all `LAN_ONLY`; only static files and `{"ok":true}`; loopback unaffected; revert restores: PASS
- 6.3 expired session → `SESSION_EXPIRED` on API and SSE: PASS (phone outbox not tested)
- 6.4 / 6.5 hard kill (`taskkill /F`) during register → charge → split-payment load: integrity ok, no visit without token, no half-applied split, no overpayment; sessions survive: PASS
- 6.6 server stopped under a logged-in page: "Offline — reconnecting…" banner, clears by itself on restart, still signed in: PASS (phone not tested)
- 6.7 print routing: **missing — out of scope** (no routing setting; 80mm → thermal printer setting, A4 → OS default)
- 6.8 flood: 4th call in a minute `RATE_LIMITED`: PASS (Session 1)
- 6.9 real power loss mid-session: PASS (Session 1)
- 6.10 not executed (changing the system timezone needs the owner's permission); code review → F-27
- 6.11 521 patients / 127 visits: list, search by name/CNIC/phone, history, day book, doctor lookup all 210–390 ms end-to-end on a debug build: PASS. UI paint time not measured (browser pane hidden, timers throttled)
- 6.12 same patient from two receptionists at once: one visit + `VISIT_ALREADY_OPEN`; two patients at once: T-002/T-003, no duplicate tokens: PASS. Found F-26 while setting up

## Proof renders (Session 1)

Token slip (fixed), 80mm receipt and A4 invoice with split payment, prescription with 3 medicines
(Rust engine), day book. Still owed: lab report with LOW/HIGH flags (Phase 3).

Session 2 added: lab report with LOW/HIGH flags and trends (`lab-report-flags.png`), lab report with
a refused test, shift close report, doctor performance.

## Not yet run

Phase 1 UI-only check (Raast confirm checkbox); Phases 6–8. Physical print not verified. No real phone tested.
