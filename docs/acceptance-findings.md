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
| F-2 | P2 | 1.16 | Visit invoiced while still in queue | Refused | Reception could complete (invoice) a visit whose token was waiting; doctor then could not order labs (`INVOICE_ALREADY_ISSUED`), visit cannot reopen | **Fixed** — `VISIT_IN_QUEUE` guard in `visit_service::set_status` + test. Needs live re-test after restart |
| F-3 | P2 | 1.16 | Shift close at handover | Receptionist can hand over and close | Close (and admin force-close) refused while any visit opened on the shift is still open (`SHIFT_HAS_OPEN_VISITS`) | Open — **decision needed**. Workaround: pause shift at handover (payments then follow the next cashier's shift), close once the queue is done |
| F-4 | P2 | 1.1 | Doctor fee | Fee applied or prefilled | `doctors.default_fee_paise` is printed on the token but never charged or prefilled; reception types it every time (revenue-leak risk) | Open |
| F-5 | P3 | 1.6 | Add charge dialog | — | Payment defaults to "Paid now · Cash"; a hurried click records cash received | Open |
| F-6 | P3 | 1.7 | Raast QR | Name upper-case | Merchant name sent as typed ("Bismi Complex Hospital"). Valid EMVCo; bank test still required | Note |
| F-7 | P3 | 1.16 | Wrong OTP on close | OTP error | Open-visit check runs before OTP check, so a wrong OTP gets the open-visits message | Open |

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
- 1.12 / 1.13 receipts refused until invoice issued: PASS (content not yet checked)
- 1.14 second receptionist opens own shift; payment posts to their shift: PASS
- 1.15 pause blocks single/bulk/paid-now/new visit, reads allowed, resume without OTP: PASS
- 1.16 close: OTP required, self-issue refused, other cashier refused: PASS; full close blocked by F-3
- 1.17 late open → `lateMinutes` 23, visible on admin active shifts: PASS
- 6.9 (unplanned real power loss mid-session): scratch DB integrity ok, no data lost, pause/resume sessions consistent, sessions still valid after restart: PASS

## Not yet run

Phase 1 invoice content (1.12–1.13) and UI checks; Phase 2 (doctor), Phases 3–8.
Physical print not verified. No real phone tested.
