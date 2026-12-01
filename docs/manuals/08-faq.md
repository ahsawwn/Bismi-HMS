# FAQ and Error Codes — Bismi Complex Hospital

**Audience:** All staff
**Use when:** A screen shows an error, a button does not work, or a record looks wrong
**Related:** `00-quick-start.md` §10, `06-emergency-procedures.md`

This manual explains every error code the application can return. The code is shown in
the red message, sometimes after the plain sentence. Look up the code, follow the action,
and only then call for help.

---

## 1. How to read an error

1. Read the plain sentence first. It usually names the record or the field.
2. Note the code in capitals, for example `SHIFT_CLOSED`.
3. Find the code in §3.
4. Follow the action in the last column.
5. If the action fails, write down the code, time, screen, and what you did.
6. Contact the administrator with that note.

![Screenshot: Error toast with a plain message and an error code](screenshots/placeholder.png)

**Do not** retry a failed payment or completion more than once without checking the
record. Duplicate clicks can create duplicate payments or invoices.

---

## 2. Before you call for help

Have these ready:

1. Your username and role.
2. The screen path, for example `/visits/184`.
3. The error code and the full message.
4. The time of the error.
5. The patient or record name.
6. A screenshot if the screen allows it.

**System administrator:** ______
**IT support:** ______

`Contact: ______`

---

## 3. Error codes

### 3.1 Access, sign-in, and session

| Code | What it means | What to do |
| --- | --- | --- |
| `UNAUTHORIZED` | No valid sign-in was sent with the request. | Sign in again. If it repeats, close the tab and reopen the app. |
| `SESSION_EXPIRED` | The 12-hour session has expired. | Sign in again. Unsaved form text may be lost; save drafts often. |
| `SESSION_ERROR` | The session could not be read or validated. | Sign in again. Close other tabs using the same login. |
| `INVALID_CREDENTIALS` | The username or password is wrong. | Check the username spelling and Caps Lock. After three failures, wait and try again. |
| `INVALID_PASSWORD` | The current password entered on the change-password screen is wrong. | Re-enter the current password. If forgotten, ask an administrator to reset it. |
| `ACCOUNT_INACTIVE` | The account has been deactivated. | Ask an administrator to reactivate the user. |
| `FORBIDDEN` | The role does not have the required permission. | Ask an administrator. Do not ask another user to perform the action on your behalf without recording it. |
| `LAN_ONLY` | The request came from outside the hospital network. | Connect to the hospital LAN, or use the desktop app. |
| `RATE_LIMITED` | Too many attempts were made in a short time. | Wait a few minutes before trying again. |
| `OTP_REQUIRED` | A shift-close or check-out code is required. | Ask another staff member to issue a code. |
| `OTP_INVALID` | The code is wrong, expired, or already used. | Request a new code and enter it once. |
| `OTP_SELF_ISSUE` | You tried to issue a code to yourself. | Ask another staff member or an administrator. |
| `SETUP_ALREADY_DONE` | An administrator already exists, so setup cannot run again. | Go to the login screen and sign in. |
| `NETWORK_ERROR` | The app could not reach the server. | Check the network cable or Wi-Fi. The app retries automatically; wait for the offline banner to clear. |

### 3.2 Shifts and shift definitions

| Code | What it means | What to do |
| --- | --- | --- |
| `SHIFT_ALREADY_OPEN` | A shift is already open. | Do not open a second shift. Check with the supervisor or the staff member who opened it. |
| `SHIFT_CLOSED` | No shift is open, so the action is blocked. | Open a shift, or ask reception to open one. |
| `SHIFT_ALREADY_CLOSED` | The shift was already closed. | Refresh the screen. Do not close it again. |
| `SHIFT_HAS_OPEN_VISITS` | The shift still has open visits. | Complete or cancel every visit, then close the shift. |
| `OPEN_SHIFTS_EXIST` | Another shift is still open for the day. | Find and close the open shift before finalising the day. |
| `SHIFT_HAS_RECORDS` | The shift has records and cannot be deleted. | Close the shift normally. Do not delete a shift with records. |
| `SHIFT_TYPE_NOT_AVAILABLE` | The selected shift type is inactive or missing. | Choose an active type, or ask an administrator to reactivate it. |
| `SHIFT_DEFINITION_EXISTS` | A shift type with that code already exists. | Use a different code or edit the existing type. |
| `SHIFT_DEFINITION_IN_USE` | The shift type is used by a recorded shift and cannot be deleted. | Deactivate it instead of deleting it. |
| `SHIFT_DEFINITION_LAST_ACTIVE` | The last active shift type cannot be removed. | Keep at least one active shift type. |

### 3.3 Day book and daily records

| Code | What it means | What to do |
| --- | --- | --- |
| `DAY_FINALIZED` | The day is finalised and read-only. | Use **Reopen day** with a reason if a correction is approved. |
| `ALREADY_FINALIZED` | The day was already finalised. | Refresh the page. Do not finalise again. |
| `NOT_FINALIZED` | The action needs a finalised day. | Finalise the day first. |
| `DAY_RECORD_NOT_FOUND` | No day record exists for that date. | Check the business date and the shift records for that date. |

### 3.4 Patients, visits, and tokens

| Code | What it means | What to do |
| --- | --- | --- |
| `PATIENT_CONFLICT` | Two patient records match the supplied phone and CNIC. The message lists the record IDs. | Open both records, confirm the identity with the patient, and use the correct record. Never merge records yourself. |
| `TOKEN_ALREADY_ISSUED` | A token already exists for that visit. | Open the visit and print the existing slip. Do not issue a second token. |
| `TOKEN_NOT_ISSUED` | The visit has no token, so the slip cannot print. | Issue the token from the visit or the queue. |
| `TOKEN_ALREADY_CALLED` | The token was already called. | Refresh the board and read the current status. |
| `TOKEN_ALREADY_CHANGED` | The token changed while you were acting. | Refresh the board. Check whether another desk completed, skipped, or cancelled it. |
| `INVALID_TOKEN_TRANSITION` | The requested status change is not allowed from the current status. | Refresh and check the status. Follow the allowed sequence: waiting → called → in consult → done. |
| `VISIT_CANCELLED` | The visit is cancelled and cannot be used. | Create a new visit if the patient returns. Do not reopen a cancelled visit without approval. |

### 3.5 Charges, payments, and invoices

| Code | What it means | What to do |
| --- | --- | --- |
| `CHARGE_ALREADY_PAID` | The charge has already been settled. | Do not add a second charge. Check the invoice or payment history. |
| `CHARGE_ALREADY_CHANGED` | The charge changed in another window before your action. | Reload the visit and check the current total. |
| `PAYMENT_ALREADY_EXISTS` | A payment is already recorded for that charge. | Check the payment record. Do not record it twice. |
| `INVOICE_ALREADY_ISSUED` | An invoice number has already been issued for the visit. | Print the existing invoice. Do not issue a new one. |
| `INVOICE_NOT_ISSUED` | The invoice number does not exist yet. | Complete the visit first. Numbers are assigned once at completion. |

### 3.6 Clinical work

| Code | What it means | What to do |
| --- | --- | --- |
| `CONSULTATION_COMPLETED` | The consultation is already complete. | Open it read-only. Do not create a second consultation for the same visit. |
| `IV_RECORDING_REQUIRED` | The action needs an IV recording first. | Record the IV medication, then retry the admission or conversion. |
| `DOCTOR_NOT_ON_DUTY` | The selected doctor is not on duty. | Choose a doctor who is present, or ask the doctor to check in. |
| `DOCTOR_INACTIVE` | The doctor is deactivated. | Ask an administrator to reactivate the doctor. |
| `DOCTOR_LINK_REQUIRED` | The user account is not linked to a doctor profile. | Ask an administrator to link the account in **Settings → Users**. |
| `DOCTOR_ALREADY_LINKED` | The doctor profile is already linked to another user. | Unlink the old user first, or choose the correct doctor. |

### 3.7 Laboratory

| Code | What it means | What to do |
| --- | --- | --- |
| `LAB_RESULT_RECORDED` | The result is already saved. | Follow the lab correction procedure. Record the correction and reason in Notes. |
| `LAB_ALREADY_REFUSED` | The test was already refused. | Read the existing refusal reason. Do not refuse it twice. |
| `LAB_ITEM_REFUSED` | The test item is refused and cannot be edited. | A new sample and a new order are required. |
| `LAB_AUTO_COMPUTED` | The test is calculated and cannot be typed. | Correct the source test results; the calculated value updates automatically. |

### 3.8 Pharmacy

| Code | What it means | What to do |
| --- | --- | --- |
| `INSUFFICIENT_STOCK` | The sale or adjustment is more than the stock on hand. | Count the shelf, check the movement history, and correct the stock with a documented adjustment before selling. |

### 3.9 Printing

| Code | What it means | What to do |
| --- | --- | --- |
| `PRINT_NO_PRINTER` | No printer is installed or selected. | Install or select a printer, then retry. |
| `PRINT_READER_MISSING` | The printer connection could not be read. | Reconnect the printer and retry. |
| `PRINT_NOT_READY` | The printer is not ready. | Check power, paper, and cover; wait and retry. |
| `PRINT_SPOOL_FAILED` | The print job could not be queued. | Clear the spool queue and retry once. |
| `PRINT_RAW_FAILED` | Raw printing failed. | Use the PDF/preview path or another printer. |
| `PRINT_REQUEST_NOT_APPROVED` | The document has not been approved for printing. | Ask the lab or doctor to approve it in **Print approvals**. |
| `PRINT_REQUEST_NOT_PENDING` | The print request is no longer waiting. | Refresh the list. It may already be approved, rejected, or printed. |

### 3.10 Users, roles, and staff

| Code | What it means | What to do |
| --- | --- | --- |
| `USERNAME_TAKEN` | The username already exists, including with different capitalisation. | Choose another username. |
| `CANNOT_MODIFY_SELF` | You tried to change your own role or active state. | Ask another administrator. |
| `LAST_ADMIN` | The last active administrator cannot be deactivated. | Create another administrator first. |
| `STAFF_INACTIVE` | The selected staff member is inactive. | Reactivate the staff record or choose another. |
| `ROLE_EXISTS` | The role code or label already exists. | Edit the existing role or choose another code. |
| `ROLE_ADMIN_RESERVED` | The admin role code is reserved. | Use a different code. |
| `ROLE_IN_USE` | Users still have this role. | Move the users to another role first. |
| `ROLE_NOT_AVAILABLE` | The role is inactive or missing. | Reactivate the role or reassign the user. |
| `ROLE_PERMISSION_NOT_ALLOWED` | A permission is outside the chosen safety profile. | Remove the permission or choose a different profile. |
| `ADMIN_ROLE_IMMUTABLE` | The built-in admin role cannot be edited. | Create a custom role instead. |

### 3.11 Attendance

| Code | What it means | What to do |
| --- | --- | --- |
| `NOT_CHECKED_IN` | The person has not checked in. | Check in first, then retry the action. |
| `ALREADY_CHECKED_IN` | The check-in already exists. | Do not check in again. Continue with the shift. |

### 3.12 System and data

| Code | What it means | What to do |
| --- | --- | --- |
| `DATABASE_ERROR` | The database rejected or failed an operation. | Note the time and screen. Do not retry repeatedly. Call IT support. |
| `FILE_SYSTEM_ERROR` | A file could not be read or written, for example a backup or export. | Check the folder permission and disk space, then retry. |
| `VALIDATION_ERROR` | The server rejected the input. | Fix the highlighted field and submit again. |
| `NOT_FOUND` | The record no longer exists. | Refresh the list. If it is still missing, tell the administrator. |
| `PASSWORD_ERROR` | Password hashing or verification failed. | Retry once. If it repeats, reset the password. |
| `PDF_ERROR` | The PDF could not be generated. | Try the other paper format or another printer. Report the document kind. |
| `INVARIANT_VIOLATED` | A business rule prevented an impossible state. | Stop. Record what you were doing and call IT support. |
| `MIGRATION_FOREIGN_KEY_VIOLATION` | A database upgrade found a broken reference. | Do not continue using the app. Restore the latest backup and call IT support. |

`Contact: ______`

---

## 4. Common questions

### 4.1 I cannot see any menu

Your role may not have access to those screens, or the sidebar is collapsed.

1. Check your role with the administrator.
2. Widen the window or use the menu button on a phone.
3. Press **Ctrl+B** to toggle the collapsed sidebar.

![Screenshot: Collapsed sidebar and the expand control](screenshots/placeholder.png)

### 4.2 The app says no shift is open

1. Ask reception to open the shift.
2. If you are reception, open the shift with the counted cash.
3. Do not open a second shift if one already exists.

### 4.3 I issued the wrong token

1. Open the token row menu.
2. Select **Cancel token** and give the reason.
3. Create a new visit or issue a new token for the correct doctor.
4. Record the correction in the desk notebook.

### 4.4 I registered the wrong patient on a visit

1. Do not delete the visit.
2. Cancel the visit if no treatment was given.
3. Create a new visit for the correct patient.
4. Tell the administrator so the audit log can be annotated.

### 4.5 I completed a visit before adding a charge

1. Open the visit.
2. Select **Reopen**.
3. Add the missing charge.
4. Select **Mark completed** again.
5. The invoice number stays the same; do not issue a new one.

### 4.6 I forgot my password

1. Ask an administrator to reset it in **Settings → Users**.
2. Sign in with the temporary password.
3. Change it at `/change-password`.

Staff cannot reset their own password without the current one.

### 4.7 Money is missing from my screen

The doctor and lab roles are deliberately blocked from seeing money. This is not a
fault. Ask reception or the administrator for a billing question.

### 4.8 A patient has two records

1. Do not merge or delete either record.
2. Note both patient IDs.
3. Confirm the correct identity with the patient.
4. Ask the administrator to resolve the duplicate.

### 4.9 The printer prints the wrong paper size

1. Check the selected format: **80mm invoice**, **half-A4 invoice**, or **A4**.
2. Check the printer's loaded paper.
3. Ask the administrator to review **Settings → Printing**.

### 4.10 A lab report will not print at reception

1. Open **Lab → Print Approvals**.
2. Confirm the report is approved.
3. Open **Ready to Print** and select **Print** or **Reprint**.
4. If the code is `PRINT_REQUEST_NOT_APPROVED`, approve it first.

### 4.11 The queue display is blank

1. Confirm the display device is on the hospital network.
2. Reload the display page.
3. On the queue screen, select **Open display window** or **Open public display**.
4. If the display still fails, use the printed token slips and tell the supervisor.

### 4.12 Two staff members opened a shift

1. Stop. Do not close either shift blindly.
2. Ask the supervisor which shift is valid.
3. Close the duplicate only after all its visits are completed or cancelled.
4. Record the correction in the handover note.

### 4.13 I need to correct a finalised day

1. Ask the administrator.
2. The administrator selects **Reopen day** and enters a reason.
3. Correct the entry.
4. Finalise the day again.

### 4.14 The screen shows “Offline — reconnecting”

1. Check the network cable or Wi-Fi.
2. Wait for the automatic retry.
3. Do not submit the same form repeatedly.
4. If it lasts more than five minutes, switch to the paper fallback in Emergency
   Procedures §10.

`Contact: ______`

---

## 5. Who to call

| Problem | First contact | Second contact |
| --- | --- | --- |
| Sign-in or password | Administrator | IT support |
| Shift or cash | Reception supervisor | Hospital manager |
| Wrong patient or duplicate | Reception supervisor | Administrator |
| Lab result or report | Lab in-charge | Doctor |
| Pharmacy stock | Pharmacy in-charge | Hospital manager |
| Printer or network | IT support | Administrator |
| Clinical emergency | Duty doctor | Medical superintendent |
| Data loss or restore | Administrator | IT support |

**Administrator:** ______
**IT support:** ______
**Hospital manager:** ______

`Contact: ______`
