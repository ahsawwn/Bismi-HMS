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

## Proof renders (Session 1)

Token slip (fixed), 80mm receipt and A4 invoice with split payment, prescription with 3 medicines
(Rust engine), day book. Still owed: lab report with LOW/HIGH flags (Phase 3).

## Not yet run

Phase 1 UI-only checks (Raast confirm checkbox, admin no-shift banner); Phases 3–8.
Physical print not verified. No real phone tested.
