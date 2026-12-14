# Bismi Complex Hospital HMS — Handover guide

Acceptance test run: 6 December 2026, three sessions, on a scratch copy of the database.
The real database was never written to; it is byte-identical to the pre-test backup
`%APPDATA%/bismi-complex-hospital/backup-before-acceptance-2026-12-06.db`.
Every finding with steps and status is in [acceptance-findings.md](acceptance-findings.md);
screenshots of the real documents are in [acceptance-proofs/](acceptance-proofs/).

**Verdict: ready for a phased go-live with a 3-day paper parallel run, after the go-live
checklist below.** No P0 was found. Both P1s found were fixed and re-tested.

## 1. What's ready

Verified end to end (desktop app, the LAN web app, and the HTTP API the phones use):

| Role | Verified working |
| --- | --- |
| Reception | CNIC-first registration (dash/no-dash/+92, walk-in with reason, shared phone question, CNIC/phone conflicts never merged), tokens, queue skip/unskip/cancel, partial / split / Raast payments with overpayment and reference guards, invoices issued once at completion, 80mm token, 80mm receipt, A4 invoice, IV slip, own shift with pause/resume and OTP close, second receptionist on her own drawer, lab print requests |
| Doctor | Own queue only, consult → prescription → lab profile → IV → complete, patient lookup (read-only, no money anywhere), print requests, staff calls (normal and urgent), 3-per-minute call limit |
| Lab | Queue with patient/doctor/token and no prices, result entry with exact calculated MCV/MCH/MCHC (not editable), male/female ranges, refusals with reason, completion notifies reception once, print approve/reject with reason, prior-result trends (same patient only) |
| Nurse | Own ward only (every Ward B read and write refused), vitals with bounds, IV running/completed (no cancel, no edits), append-only notes (enforced in the database), Call Doctor rings the admitting doctor; no access to any money or patient-wide data |
| Admin | Browses without a shift (amber banner); payments post to the running cashier's shift and are refused when no cashier runs; shift oversight with late minutes and variance; force close with reason; day book finalize / reopen / re-finalize; backup and restore (with safety copy); audit log including account changes; user management; hospital settings; PDF templates; day book, shift close and doctor performance reports — every figure checked by hand |
| Resilience | Real power loss mid-session and a forced process kill during payments: no corruption, no half-written payment or visit, sessions survive. Two receptionists registering the same patient at once: one visit, no duplicate tokens. LAN guard refuses devices outside the hospital subnet. Offline banner on the web app clears by itself. 500+ patients: every list/search under 0.4 s |

Coverage: 69 scenarios. 54 passed first time (phone flows at API level, 6.1/6.2 simulated on one
PC), 8 passed after a fix in this run, 5 could not be run here (offline phone save and cache, phone
background and force-quit notifications, timezone change) and 2 are features that do not exist
(external lab routing, printer routing). Physical printing is outside the scenarios and not verified. 301 backend tests pass; `cargo clippy -D warnings` clean.

Fixed during acceptance (each re-tested live): profile-test refusals failed with a database
error (P1); shifts could be opened for any past or future date, moving money between day books
(P1); CNIC/phone cut on thermal slips; invoicing a patient still in the queue; refusals blocked
after invoicing; UTC times on A4 documents and shift report; raw category codes on invoices; no
audit for account changes; no LOW/HIGH flags in the visit packet's lab table.

## 2. Known limitations

- **Phones were not tested on real hardware in this run.** Phone flows were tested through the
  same server endpoints. Still to check on a real staff phone: offline consult save and sync,
  notifications while backgrounded, ringing for urgent calls, and that force-quit stops
  notifications. Android limits (force-stop, battery savers, Infinix/Tecno freezing the
  listener) are documented in `docs/mobile-setup.md`; push wake is what reaches those phones.
- **Physical printing not verified.** All PDFs were generated and inspected; the 55 mm lab
  report top margin still has to be measured against the real letterhead.
- **Visit packet** still uses the older Rust layout (hospital header, no pathologist signature);
  it now flags LOW/HIGH. Hand patients the individual lab report, not the packet.
- **External lab dispatch and printer routing do not exist.** 80mm documents go to the thermal
  printer set in settings; A4 goes to the Windows default printer.
- The Settings timezone field has no effect: dates follow the Windows clock.
- **Walk-in lab receipts print at the reception desk only.** For lab Bluetooth printing: pair printer in Settings → Printing on the lab phone. If Bluetooth unavailable, PDF opens on screen for patient photo. (Decided instead: lab phones register walk-ins without money ("Walk-in" on the lab Queue) and reception collects and prints the receipt from the visit page. Bluetooth printing on the lab phone is not built, because the receipt shows prices.)

## 3. Known issues (fix in v1.1, in this order)

1. **F-21 (P2)** Cancelling a token on a part-paid visit keeps the money in the day book but hides it
   from the patient's billing page and asks nothing about a refund. Workaround: reverse the
   payment from /payments if the patient is owed it.
2. **F-4 (P2)** The doctor's fee prints on the token but is never charged or pre-filled. Reception
   must add "Doctor fee" by hand for every visit — check daily that no visit has Rs 0.
3. **F-18 (P2)** The lab can complete an order with blank results. Train lab staff to refuse, not
   skip, a test they cannot do.
4. **F-3 (P2, workaround accepted)** A shift cannot close while visits it opened are still open.
   Pause at handover; close once the queue is done (or the admin force-closes).
5. **F-27 (P2)** Timezone setting unused (see checklist).
6. P3s: add-charge dialog defaults to "Paid now · Cash" (F-5); 80mm receipt does not list the tests
   inside a profile (F-10); doctor's "recent patients" lists queued patients too (F-12); admin
   expenses without a shift are not tied to a drawer (F-22); shift report "Revenue" counts only
   visits created on that shift (F-24); patient list is not paged (F-28); wrong OTP shows the
   open-visits message first (F-7).

## 4. Go-live checklist

The hospital admin verifies before day 1:

- [ ] All staff have user accounts with correct roles; nurses linked to staff with a ward
- [ ] Doctors' PMDC numbers entered; **pathologist name and PMDC set in Settings → Lab** (empty today, so the lab report signature line prints blank)
- [ ] **Paediatric reference ranges added** in the lab test catalogue (only adult ranges exist; an 8-year-old would be flagged against adult limits)
- [ ] **Prescription template compared and switched to the new A4 layout** in Settings → Templates (the default prints a hospital header over the letterhead and has no doctor signature/PMDC)
- [ ] Windows timezone is **Pakistan Standard Time** with automatic time on the server PC
- [ ] Raast: test one real payment with the bank app before enabling; never mark paid without seeing success on the patient's phone
- [ ] Printers configured; test prints done; lab report checked against the letterhead (55 mm top)
- [ ] Backup drives connected, first backup made and opened
- [ ] UPS tested, runtime noted
- [ ] Server PC: Settings → General → "Start Bismi automatically on Windows login" on; reboot once and check a phone reaches the server before anyone signs in
- [ ] Each staff phone: app installed, signed in, one test urgent call rings
- [ ] Staff trained on their role (30 min each, see section 5)
- [ ] Paper register kept in parallel for 3 days; day book compared with it each evening
- [ ] Emergency contact list printed and posted
- [ ] Test accounts: none exist in the real database (verified); delete `docs/acceptance-credentials.md` if present

## 5. Training notes

**Reception**
1. Search before registering: type CNIC, phone or name; the form opens only when nothing matches. "Same person?" on a shared phone is a real question — never guess.
2. Add the doctor fee to every visit; complete (invoice) a visit only after the doctor finishes. Collect balances any time later.
3. At handover **pause** your shift; close it with an OTP from a colleague or admin once your visits are done. Count cash carefully: the variance is recorded.
4. Lab-only patients: Queue → **Walk-in Lab Patient** → patient, tests, amount → Confirm. The 80mm slip shows when results are ready; tell the patient to keep it. A part payment prints the balance due before collection.

**Doctor**
1. Turn "on duty" on at the start of your session, or reception cannot give you tokens.
2. Finish the consult with Complete so the token closes and reception can invoice.
3. Use Emergency only for emergencies: it rings every phone.

**Lab**
1. Results autosave; Complete is an explicit tap once every test has a result **or a refusal with a reason**.
2. Refuse a clotted or missing sample instead of leaving it blank.
3. Approve or reject reception's print requests promptly; give a reason when rejecting.

**Nurse**
1. Record vitals at least every 4 hours (the bed turns red after 4 h).
2. Mark IV Running when it starts and Completed when it ends; you cannot edit the order.
3. Notes cannot be changed after saving — write them carefully.

**Admin**
0. The app runs in the system tray. Closing the window does not stop the server. To fully quit, right-click tray → Quit Bismi.
1. Finalize the day book each evening after every shift is closed; reopen only with a reason.
2. Make a backup every day and keep one off the PC.
3. Watch /shifts for late openings and cash variance.

Common mistakes seen in testing: forgetting the doctor fee; invoicing before the doctor finished
(now blocked); picking the wrong shift date (now limited to today or last night); leaving lab
tests blank instead of refusing them.

## 6. Test credentials to delete

The acceptance run used these accounts **only in the scratch database copy**:
`admin_test`, `recep1`, `recep2`, `doctor1`, `doctor2`, `doctor3` (deactivated), `lab1`, `nurse1`,
plus test doctors (Dr. Ahmed Khan, Dr. Fatima Bibi), Ward A/B, and test patients.
The real database contains none of them (checked byte-for-byte against the pre-test backup).
**DELETE ALL BEFORE GOING LIVE** if any are ever recreated; delete `docs/acceptance-credentials.md`
(local only, not committed).

## 7. First-run: Bismi defaults

On a **fresh install**, the setup wizard has two steps: (1) the administrator account, with a
real password, then (2) "Load your hospital's data?" with the box ticked. Leaving the box
ticked creates the hospital's doctors, staff, wards, beds and their sign-in accounts in one
transaction (`seed_service`, audit event `seed.loaded`). The seed refuses (`SEED_REFUSED`) once
any doctor, ward, staff member or second user exists, so it can never overwrite real data.

| Username | Name | Role |
| --- | --- | --- |
| `imad` | Dr. Imad Aurangzeb | doctor (Medical Officer) |
| `shoaib` | Shoaib Aziz | doctor (Medical Officer) |
| `azhar` | Azhar Husain Ch | doctor (Medical Specialist) |
| `sheza` | Sheza Tahir | doctor (Peads Specialist) |
| `ambreen` | Ambreen | doctor (Gynecologist) |
| `anusha` | Anusha | nurse, Ward A (LVH / Nurse) |
| `sundas` | Sundas | nurse, Ward A |
| `shehzad` | Shehzad | nurse, Ward A |
| `hassan.raja` | Hassan Raja | nurse, Ward A (OT Technician) |
| `hassan` | Hassan Tariq | reception |

Wards: Ward A (A-01…A-03), Ward B (B-01…B-04), both Rs 2,500 a night; Private Room (PR-01),
Rs 6,000 a night. Doctor fees: Rs 500 (MOs), Rs 1,000 (specialists), Rs 1,500 (gynae).
Salaries are 0 and phone numbers blank: fill them in under Settings → Staff.

- **Passwords.** All seeded accounts share one temporary password and must change it at first
  sign-in (desktop and phone). The wizard shows it once on the credentials screen, with Copy all,
  **Download TXT** (`bismi-credentials.txt`, saved to the admin PC's Downloads folder) and
  **Print slips** (one slip per person). Store the TXT file offline or delete it once every slip is handed out.
- **Lost or forgotten password:** Settings → Users → Reset password. A reset does not force another change, so give the person a password they will keep, or have them use Change password (the key icon in the sidebar, or the phone profile) afterwards.
- **Skipped at setup?** Settings → About shows "Bismi defaults not loaded" with a button, but only
  while the admin is the only account and nothing else exists. Once loaded it shows the date instead.
- **Starting over:** delete `%APPDATA%/bismi-complex-hospital/bismi.db` and reinstall, or add
  records by hand in Settings.

## 8. Troubleshooting

**"Your role does not allow this action" / "Your role (…) does not have the '…' capability"**

Ask the admin to open Settings → Roles and check the capability the error names for that user's
role. If it's **already checked**, the user just needs to log out and log back in (every request
re-reads permissions live, so this is a rare case — usually the role was fixed a moment ago and
the client still shows the old error). If it's **unchecked**, that's the cause: re-check it, save,
and have the user log out and log back in. Removing `consult`, `queue`, `prescriber` or `duty`
from a role now needs typed "REMOVE" confirmation precisely to make this mistake rare — see the
CLAUDE.md pitfall on critical capabilities.
