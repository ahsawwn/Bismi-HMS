# Reception Manual — Bismi Complex Hospital

**Audience:** Receptionists, front-desk staff, token desk
**Landing screen:** `/queue` (sidebar **Today**)
**You can also use:** Visits, Patients, Ready to Print, Attendance, Duty Roster, Daily Records (read)
**Read first:** Quick Start §5 (opening a shift)

Reception controls the patient's first contact with the hospital: registration, the
token, the charges, the invoice, and the printed slip. Doctors, the lab, and pharmacy
depend on the records you create, so accuracy at this desk matters more than speed.

---

## 1. Your role and your screens

Reception can:

- Register patients and create visits.
- Issue, recall, skip, and cancel queue tokens.
- Add charges and record the payment method.
- Print token slips and invoices.
- Print lab reports and prescriptions sent to the print inbox.
- Issue shift-close codes to other staff.
- Read daily records and finance screens.

Reception cannot:

- Delete visits, patients, charges, or users.
- Change laboratory results.
- Close the day book.
- Open the application without an open shift.

| Task | Screen | Sidebar path |
| --- | --- | --- |
| Live queue | `/queue` | Today → Today |
| Visits list | `/` | Visits & Tokens → Visits |
| Visit detail | `/visits/:id` | Open from Visits |
| Patients | `/patients` | Patients → Patients |
| Print inbox | `/print-inbox` | Visits & Tokens → Ready to Print |
| Attendance | `/attendance` | Today → Attendance |
| Duty roster | `/roster` | Today → Duty Roster |
| My roster | `/my-roster` | My Work → My Roster |

![Screenshot: Reception landing screen showing the Queue page and sidebar groups](screenshots/placeholder.png)

---

## 2. Opening the shift

Everything at reception depends on the open shift. If the screen says **Open a shift
to continue**, no token can be issued.

1. Sign in.
2. Confirm the **Shift type** with the supervisor.
3. Confirm the **Business date**.
4. Count the cash in the drawer.
5. Enter the counted amount in **Opening cash (PKR)**.
6. Select **Open shift**.
7. Check that the queue screen loads and the token board is empty or shows the
   expected earlier tokens.

![Screenshot: Open shift screen with Shift type, Business date, and Opening cash fields](screenshots/placeholder.png)

**Note:** If the screen shows `SHIFT_ALREADY_OPEN`, a shift is already open, possibly
by another receptionist. Do not open a second one. Check with the supervisor.

**Do not** enter an opening cash figure that you have not counted.

---

## 3. Registering a patient and creating a visit

A new visit registers the patient and issues the token in one step. The doctor must
be on duty before you can register.

### 3.1 New patient

1. Open **Today → Today** or **Visits & Tokens → Visits**.
2. Select **New visit**.
3. In the **Patient** field, select **Register patient**.
4. Enter the patient's **Name**.
5. Enter the **Phone** number. Use the format shown, for example `0300-1234567`.
6. If the same phone already exists, the screen lists **Existing patients with this
   phone**. Stop and open the existing record instead of creating a duplicate.
7. If the patient has a CNIC, enter it in **CNIC**.
8. If the patient has no CNIC, tick **No CNIC available (walk-in)** and enter a
   **Reason**.
9. Select **Gender**.
10. Enter **Date of birth** or **Age (years)**.
11. Select **Blood group** if known.
12. Enter **Address**, **Allergies**, **Chronic conditions**, and **Notes** where known.
13. Select **Register patient**.
14. The patient is saved and selected on the visit form.

![Screenshot: Register patient dialog with name, phone, CNIC, gender, and age fields](screenshots/placeholder.png)

**Note:** Allergies and chronic conditions are clinical safety fields. Never leave a
known allergy out because the patient is in a hurry.

### 3.2 Existing patient

1. Select **New visit**.
2. In the **Patient** field, type the patient's name or phone.
3. Select the correct patient from the results.
4. Confirm the phone number and CNIC with the patient.
5. If the details are wrong, close the visit form and correct the patient record first
   (see §8.2).

![Screenshot: Patient picker with search results and the selected patient](screenshots/placeholder.png)

### 3.3 Choosing the doctor

1. Select the **Doctor** field.
2. Choose an on-duty doctor from the list.
3. If the list says **No doctor is on duty**, stop. Ask a doctor to check in before
   registering patients. The error code is `DOCTOR_NOT_ON_DUTY`.

![Screenshot: Doctor selection showing on-duty doctors and their fees](screenshots/placeholder.png)

### 3.4 Reception notes and token issue

1. Enter **Reception notes (optional)**, for example `Walk-in` or `Referred by clinic`.
2. Check the patient, doctor, and notes.
3. Select **Register & issue token**.
4. The confirmation shows **Token issued**, the large token number, the patient name,
   the doctor name, and the visit number.
5. Select **Print slip** if the printer is ready.
6. Select **Next patient** to register another patient, or **Done** to close.

![Screenshot: Token issued confirmation with token number, patient, doctor, and print buttons](screenshots/placeholder.png)

**Note:** If the token number does not print, the visit and token still exist. Open
the visit from **Visits** and select **Print token slip**. Do not create a second visit.

**Note:** If the screen shows `PATIENT_CONFLICT`, two patient records match the phone
and CNIC. Open the records named in the message, confirm with the patient which one is
correct, and continue with that record. Never merge records yourself.

---

## 4. Working the token board

The queue screen updates every 5 seconds. Group the board by doctor, and use the
business-date filter when you need an earlier day.

### 4.1 Reading the board

| Column or badge | Meaning |
| --- | --- |
| Token | The patient's queue number |
| Patient | Patient name |
| Doctor | The doctor the token belongs to |
| Status | Waiting, Called, In consult, Done, Skipped, Cancelled |
| Waiting time | How long the patient has waited |

![Screenshot: Token board with several waiting tokens and status badges](screenshots/placeholder.png)

### 4.2 Recall a patient

1. Find the token on the board.
2. Open the row menu.
3. Select **Recall patient**.
4. The token is called again and the waiting-room display updates.

![Screenshot: Row menu with Recall patient, Mark done, Skip token, and Cancel token](screenshots/placeholder.png)

**Note:** Use **Recall patient** when the patient did not hear the first call. Do not
issue a new token.

### 4.3 Mark a token done

1. Open the row menu.
2. Select **Mark done**.
3. The token leaves the waiting list.

Only mark done when the consultation is actually finished. The doctor normally does
this from the Doctor Queue.

### 4.4 Skip a token

1. Open the row menu.
2. Select **Skip token**.
3. The token moves to the skipped state and the next patient is called.

Use skip when the patient is not present after a reasonable call. Record the time in
the desk notebook.

### 4.5 Unskip a token

1. Find the skipped token.
2. Open the row menu.
3. Select **Unskip token**.
4. The token returns to the waiting list in its original order.

### 4.6 Cancel a token

1. Open the row menu.
2. Select **Cancel token**.
3. Read the warning and give a reason if asked.
4. Confirm.

Cancelled tokens cannot be restored. If the patient returns, create a new visit.

### 4.7 Reprint a token slip

1. Open the token row menu.
2. Select **Print token slip**.
3. Collect the slip from the printer.

**Note:** `TOKEN_ALREADY_CALLED`, `TOKEN_ALREADY_CHANGED`, and `INVALID_TOKEN_TRANSITION`
mean the token moved while you were acting. Refresh the board and check the current
status before trying again.

---

## 5. Visit charges and payments

Charges are added to the visit as services are delivered. Each charge has a category,
an amount, a description, and a payment method.

### 5.1 Add a charge

1. Open **Visits** and select the patient's visit, or select **Open visit** from the
   token menu.
2. In the **Charges** card, select **Add charge**.
3. Select the **Category**: **Doctor fee**, **Lab**, **Pharmacy**, or **Other**.
4. Select the **Payment method**: **Cash**, **Card**, **Online**, or **Unpaid**.
5. Enter a **Description**, for example `Consultation — Dr Salim`.
6. Enter the **Amount (PKR)**.
7. Select **Add charge**.
8. Confirm the new line and the updated **Total**.

![Screenshot: Add charge dialog with category, payment method, description, and amount](screenshots/placeholder.png)

**Note:** Use **Unpaid** only when the patient will pay later. An unpaid charge is
visible to finance and must be settled before the day is finalised.

### 5.2 Correct a charge

1. Open the visit.
2. Find the charge line.
3. Select the delete icon on that line.
4. Read **Delete charge?** and confirm.

Only an administrator can delete. If the delete icon is not shown, ask the
administrator.

**Do not** add a negative charge to correct a mistake. Delete the wrong charge and add
the correct one.

### 5.3 Charges that are already paid

If the screen shows `CHARGE_ALREADY_PAID`, the charge has been settled. Do not add a
second charge for the same service. Check the invoice or ask the administrator.

If the screen shows `PAYMENT_ALREADY_EXISTS`, a payment is already recorded for that
charge.

---

## 6. Completing a visit and issuing the invoice

The invoice number is assigned once, when the visit is completed. It is never assigned
on a draft and never re-issued.

1. Open the visit.
2. Confirm every service has a charge.
3. Confirm the payment method on each charge.
4. Select **Mark completed**.
5. The visit status changes to **Completed** and an invoice number is issued.
6. The invoice buttons appear: **Print 80mm invoice** and **Print half-A4 invoice**.

![Screenshot: Completed visit with invoice number and both invoice print buttons](screenshots/placeholder.png)

**Do not** complete a visit before all charges are entered. Reopening a completed visit
is possible with **Reopen**, but it creates extra work and an audit entry.

**Note:** `CHARGE_ALREADY_CHANGED` means the charge changed in another window. Reload
the visit and check the current total.

**Note:** `INVOICE_ALREADY_ISSUED` means the invoice already exists. Print it; do not
try to issue another.

### 6.1 Cancel a visit

1. Open the visit.
2. Select **Cancel visit**.
3. Confirm.

A cancelled visit stays in the records but must not be used for treatment or billing.
If the patient returns, create a new visit.

### 6.2 Reopen a cancelled or completed visit

1. Open the visit.
2. Select **Reopen**.
3. Confirm.

Reopen only when the supervisor approves it. The action is recorded in the audit log.
If the **Reopen** button is not shown, ask an administrator to reopen the visit.

---

## 7. Printing

### 7.1 Token slip

1. Open the visit or the token row menu.
2. Select **Print token slip**.
3. Check that the printer is online and has 80 mm paper.
4. Hand the slip to the patient and point out the token number and doctor.

![Screenshot: Printed token slip with token number, patient name, doctor, and date](screenshots/placeholder.png)

### 7.2 Invoice

1. Open the completed visit.
2. Select **Print 80mm invoice** for a thermal receipt, or **Print half-A4 invoice**
   for a half-page invoice.
3. Check the preview if one opens.
4. Confirm the print.
5. Stamp or sign the invoice if hospital policy requires it.

![Screenshot: Invoice preview with patient details, charges, total, and payment methods](screenshots/placeholder.png)

### 7.3 If printing fails

| Code | First action |
| --- | --- |
| `PRINT_NO_PRINTER` | Check that a printer is installed and selected |
| `PRINT_READER_MISSING` | Reconnect the printer and try again |
| `PRINT_NOT_READY` | Wait for the printer to finish warming up |
| `PRINT_SPOOL_FAILED` | Clear the print queue and retry once |
| `PRINT_RAW_FAILED` | Use the PDF/preview path or another printer |

Full explanations are in FAQ §3.

---

## 8. Patients directory

### 8.1 Find a patient

1. Open **Patients**.
2. Type a name, phone, or CNIC in the search field.
3. Select the patient row.
4. The patient detail shows visits, contact details, and clinical notes.

![Screenshot: Patients list with search field and patient rows](screenshots/placeholder.png)

### 8.2 Edit a patient

1. Open the patient record.
2. Select **Edit patient**.
3. Correct the field.
4. Select **Save changes**.

**Note:** Changing a phone number can create a duplicate warning. Check the existing
records before saving.

**Note:** You cannot delete a patient. If a record was created by mistake, report it to
the administrator.

---

## 9. Print inbox (sidebar: Ready to Print)

Doctors and lab staff send documents to reception. The inbox refreshes automatically.

1. Open **Visits & Tokens → Ready to Print**.
2. The page title is **Print inbox**.
3. Find the patient and the document type: **Prescription**, **Lab report**,
   **Invoice**, **Print packet**, or **Billing handoff**.
4. Select **Print** (or **Reprint** if it was printed before).
5. If the desktop printer is available, **Print A4** sends it directly.
6. Hand the document to the patient.
7. Mark or confirm the item as printed.

![Screenshot: Print inbox with a prescription and a lab report ready to print](screenshots/placeholder.png)

**Note:** A **Billing handoff** comes from lab intake. It tells reception to collect
payment for lab tests ordered at the lab desk. Add the charges to the visit (see §5)
before completing it.

---

## 10. Attendance and shift-close codes

Reception can issue a shift-close code to another staff member. A person can never
issue a code to themselves.

### 10.1 Check in

1. Use **Check in** in the top bar at the start of duty.
2. The button changes to **On duty since** with the time.
3. Check-out requires a code from another staff member.

![Screenshot: Top bar showing Check in and the On duty since state](screenshots/placeholder.png)

### 10.2 Issue a shift-close code

1. Open **Today → Attendance**.
2. Find the staff member who needs to close the shift.
3. Select the code action on that row.
4. A **Shift-close code** dialog shows the code.
5. Read the code to the staff member, or let them read it from the screen.
6. Close the dialog. The code is shown once.

![Screenshot: Shift-close code dialog with a large six-digit code](screenshots/placeholder.png)

**Note:** `OTP_SELF_ISSUE` means you tried to issue a code to yourself. Ask another
staff member.

**Note:** `NOT_CHECKED_IN` means the person has not checked in today. They must check
in first.

**Note:** `ALREADY_CHECKED_IN` means the check-in already exists. Do not repeat it.

### 10.3 Check out

1. Select **On duty since …** in the top bar.
2. Enter the code received from another staff member.
3. Select **Check out**.
4. The worked time is shown.

![Screenshot: Check out dialog with the code field](screenshots/placeholder.png)

---

## 11. Closing the shift

1. Clear the token board: complete, skip, or cancel every remaining token.
2. Confirm every visit is completed or cancelled.
3. Confirm every charge is paid or deliberately marked unpaid.
4. Count the cash drawer.
5. Open the shift menu and select **Close shift**.
6. Enter **Actual cash counted (PKR)**.
7. Add **Notes (optional)** if the cash is short or over.
8. Enter the shift-close code from another staff member.
9. Select **Close shift**.

![Screenshot: Close this shift dialog with actual cash, notes, and code fields](screenshots/placeholder.png)

**Note:** Closing the shift also checks you out.

**Note:** If the screen shows `SHIFT_HAS_OPEN_VISITS`, visits are still open. Finish
them first.

**Note:** If the screen shows `OPEN_SHIFTS_EXIST`, another shift is still open. Find
the owner and close that one first.

**Note:** `OTP_REQUIRED` means the code field was empty. `OTP_INVALID` means the code
was wrong or expired. Request a new code.

After closing, the day appears in **Daily Records**. Reception can read it but cannot
finalise it. See Admin Manual §6.

---

## 12. Handover

At the end of every shift, write the handover note:

1. Cash counted and actual figure.
2. Tokens left open and why.
3. Unpaid charges and patient names.
4. Printing problems.
5. Patients who were told to return.
6. Any incident, with time and staff names.

Give the note to the incoming receptionist and the supervisor.

![Screenshot: Handover notebook page with the six handover headings](screenshots/placeholder.png)

**Supervisor:** ______

`Contact: ______`
