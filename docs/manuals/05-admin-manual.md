# Admin Manual — Bismi Complex Hospital

**Audience:** Administrator, owner, authorised manager
**Landing screen:** `/` (Visits)
**You can use:** Every screen, including Settings, Owner ops, Payroll, Reports, Backup, Audit
**Read first:** Quick Start §3 to §5

The administrator is the only role that can change users, roles, hospital settings,
backups, and the day book after finalisation. Every administrative action is recorded
in the audit log.

---

## 1. Your role and your screens

Administrators can:

- Create and deactivate users, reset passwords, and link staff or doctor profiles.
- Create roles and change their capabilities within a fixed safety profile.
- Manage doctors, staff, wards, beds, IV items, lab and pharmacy settings.
- Finalise and reopen the day book.
- Record expenses, income, payroll, and print reports.
- Configure printing, templates, shift types, and the LAN server.
- Create and restore backups.
- Read the audit log.

Administrators must not:

- Share the administrator login.
- Delete records to hide a mistake. Correct with a proper entry and note.
- Change a completed clinical record without a documented reason.
- Restore a backup without a current backup first.

| Task | Screen | Sidebar path |
| --- | --- | --- |
| Users | `/settings/users` | Admin → Settings → Users |
| Roles | `/settings/roles` | Admin → Settings → Roles |
| Doctors | `/settings/doctors` | Admin → Settings → Doctors |
| Staff | `/settings/staff` | Admin → Settings → Staff |
| Hospital details | `/settings/hospital` | Admin → Settings → Hospital |
| Day book | `/daily-records` | Finance → Daily Records |
| Payroll | `/payroll` | Finance → Payroll |
| Reports | `/reports` | Finance → Reports |
| Backup | `/settings/backup` | Admin → Settings → Backup |
| Audit log | `/settings/audit` | Admin → Settings → Audit Log |
| Server & LAN | `/settings/server` | Admin → Settings → Server & LAN |
| Owner view | `/owner` | Admin → Owner Dashboard |

![Screenshot: Admin sidebar with Finance and Admin groups expanded](screenshots/placeholder.png)

---

## 2. Daily oversight

1. Open **Owner Dashboard** and check the live floor.
2. Open **Finance → Daily Records** and confirm the previous day is finalised.
3. Open **Admin → Settings → Audit Log** and scan the last 24 hours for unexpected
   deletions, role changes, or restores.
4. Check the pharmacy **Low stock** count.
5. Check the lab print approvals and the reception print inbox.
6. Confirm every shift from yesterday is closed.

![Screenshot: Owner ops with today's visits, collections, and department counts](screenshots/placeholder.png)

---

## 3. Users

### 3.1 Add a user

1. Open **Admin → Settings → Users**.
2. Select **Add user**.
3. Enter a **Username**.
4. Enter the user's **Full name**.
5. Select the **Role**.
6. If the role is Doctor, choose the doctor profile in the doctor field.
7. If the user is staff, choose the staff link, or leave **No staff link**.
8. Enter a **Password (min. 8)**.
9. Confirm the password.
10. Select **Create user**.
11. Give the password to the user privately. They should change it at first sign-in.

![Screenshot: Add staff user dialog with username, role, doctor link, and password](screenshots/placeholder.png)

**Note:** `USERNAME_TAKEN` means the username already exists, including with different
capitalisation. Choose another.

**Note:** `DOCTOR_ALREADY_LINKED` means the doctor profile is already linked to another
user. Unlink the old user first or choose the correct doctor.

**Note:** `STAFF_INACTIVE` means the selected staff member is inactive. Reactivate the
staff record or choose another.

### 3.2 Edit a user

1. Open **Users**.
2. Select **Edit** on the user row.
3. Change the full name, role, or link.
4. Select **Save changes**.

**Note:** `CANNOT_MODIFY_SELF` means you tried to change your own role or active state.
Ask another administrator.

### 3.3 Reset a password

1. Open **Users**.
2. Open the user row menu.
3. Select the reset action.
4. Enter and confirm the new password.
5. Select **Reset password**.
6. Tell the user to sign in and change it.

![Screenshot: Reset password dialog for a staff user](screenshots/placeholder.png)

### 3.4 Deactivate a user

1. Open **Users**.
2. Select **Deactivate** on the user row.
3. Confirm.

Deactivation keeps the audit history. Do not delete users.

**Note:** `LAST_ADMIN` means you tried to deactivate the last active administrator.
Create another administrator first.

**Note:** `ACCOUNT_INACTIVE` means the user tried to sign in while deactivated.

---

## 4. Roles and permissions

The six built-in roles have fixed safety profiles. You can add roles, rename them, and
choose capabilities inside a profile, but you cannot give a role more power than its
profile allows.

| Profile | Intended for |
| --- | --- |
| admin | Full system administration |
| reception | Front desk, queue, billing, print |
| doctor | Clinical work, no money |
| lab | Laboratory work, no money |
| pharmacy | Stock and pharmacy movements |
| accountant | Finance only |

### 4.1 Add a role

1. Open **Admin → Settings → Roles**.
2. Select **Add role**.
3. Enter the role **Label**.
4. Choose the **Profile**.
5. Tick the allowed **Permissions**.
6. Save.

![Screenshot: Add role dialog with profile and permission checkboxes](screenshots/placeholder.png)

**Note:** `ROLE_EXISTS` means the role code or label already exists.
**Note:** `ROLE_ADMIN_RESERVED` means the admin role code is reserved.
**Note:** `ROLE_PERMISSION_NOT_ALLOWED` means a selected permission is outside the
chosen profile. Remove it or choose a different profile.

### 4.2 Edit a role

1. Open **Roles**.
2. Select **Edit** on the role row.
3. Change the label, order, or permitted capabilities.
4. Save.

**Note:** `ADMIN_ROLE_IMMUTABLE` means the built-in admin role cannot be edited.
**Note:** `ROLE_IN_USE` means users still have this role. Move them first.

### 4.3 Deactivate a role

1. Open **Roles**.
2. Select the deactivate action.
3. Confirm.

**Note:** `ROLE_NOT_AVAILABLE` means a user was assigned a role that is inactive or
missing. Reactivate the role or reassign the user.

---

## 5. Doctors and staff

### 5.1 Add a doctor

1. Open **Admin → Settings → Doctors**.
2. Select **Add doctor**.
3. Enter the doctor's name and specialty.
4. Enter the **Default consultation fee**.
5. Save.
6. Link the doctor to a user account in **Users** (see §3.1).

![Screenshot: Add doctor dialog with name, specialty, and default fee](screenshots/placeholder.png)

**Note:** `DOCTOR_INACTIVE` means the doctor is deactivated and cannot receive tokens.
Reactivate the doctor before the shift.

### 5.2 Edit a doctor

1. Open **Doctors**.
2. Select **Edit**.
3. Change the name, specialty, or fee.
4. Select **Save changes**.

Changing the default fee does not change charges already added to a visit.

### 5.3 Add a staff member

1. Open **Admin → Settings → Staff**.
2. Select **Add staff member**.
3. Enter the name and role.
4. Enter the phone number.
5. Enter the **Monthly salary**.
6. Enter the joining date.
7. Leave **Active** ticked.
8. Save.

![Screenshot: Add staff member dialog with role, phone, salary, and joining date](screenshots/placeholder.png)

### 5.4 Deactivate a staff member

1. Open **Staff**.
2. Select **Deactivate** on the row.
3. Confirm.

Use **Reactivate** to restore the staff member. Staff are never deleted, so payroll
history stays intact.

---

## 6. Day book and daily records

The day book is the cash record for one business date:

`opening + income − expense − payroll = closing`

### 6.1 Read a day

1. Open **Finance → Daily Records**.
2. Select **Open today** or a date from the list.
3. Read the cards: **Opening balance**, **Patient charges**, **Closing balance**.
4. Read the **Shifts**, **Other income**, **Expenses**, **Payroll**, and **Day notes**
   sections.

![Screenshot: Day Book page with totals and shift table](screenshots/placeholder.png)

### 6.2 Finalise the day

1. Confirm every shift for the date is closed.
2. Confirm every expense, income entry, and salary payment is recorded.
3. Open the day from **Daily Records**.
4. Enter **Finalized by**.
5. Add **Day notes** if needed.
6. Select **Finalize day**, or press **Ctrl+Enter**.
7. The page becomes read-only.

![Screenshot: Finalize day bar with Finalized by and Day notes](screenshots/placeholder.png)

**Note:** `OPEN_SHIFTS_EXIST` means a shift is still open. Close it first.
**Note:** `DAY_FINALIZED` or `ALREADY_FINALIZED` means the day is already finalised.
Use **Reopen day** if a correction is genuinely needed.

### 6.3 Reopen the day

1. Open the finalised day.
2. Select **Reopen day**.
3. Enter the **Reason**.
4. Confirm.
5. Correct the entries.
6. Finalise the day again with the same or a new **Finalized by** name.

![Screenshot: Reopen day dialog with the required reason field](screenshots/placeholder.png)

**Note:** `DAY_RECORD_NOT_FOUND` means no day record exists for that date. Check the
business date and the shift records.

### 6.4 Save day notes

1. Open the day.
2. Enter the note in **Day notes**.
3. Select **Save notes**.

Notes are for explanations, not for hiding a shortage. State the amount and the reason.

---

## 7. Finance screens

### 7.1 Expenses

1. Open **Finance → Expenses**.
2. Select **Add expense**.
3. Enter the category, description, amount, and date.
4. Save.

**Note:** A pharmacy purchase already posts an expense. Do not enter it twice.

### 7.2 Income

1. Open **Finance → Income**.
2. Select **Add misc income**.
3. Enter the source, description, **Amount (PKR)**, **Payment method**, and date.
4. Save.

**Note:** Patient charges post automatically. Use this screen for other income only.

### 7.3 Payroll

1. Open **Finance → Payroll**.
2. Choose the month.
3. Select **Record payment**.
4. Select the **Staff member**.
5. Enter the **Amount (PKR)**.
6. Enter **Paid on**.
7. Select the **Payment method**.
8. Add **Notes (optional)**.
9. Select **Record payment**.

One payment is allowed per staff member per month.

![Screenshot: Record salary payment dialog with staff, amount, and method](screenshots/placeholder.png)

### 7.4 Invoices

1. Open **Finance → Invoices**.
2. Search by invoice number, patient, or date.
3. Select the invoice to open its PDF.
4. Print or hand over the copy.

Invoice numbers are assigned once when a visit is completed. Do not create a manual
invoice number.

---

## 8. Shift types

1. Open **Admin → Settings → Shift Types**.
2. Read the table: **Code**, **Label**, **Order**, **Status**.
3. Select **Add shift type** to create one.
4. Enter the code, label, and order.
5. Save.

![Screenshot: Shift types table with code, label, order, and status](screenshots/placeholder.png)

**Note:** `SHIFT_DEFINITION_EXISTS` means the code already exists.
**Note:** `SHIFT_DEFINITION_IN_USE` means the type is used by a shift and cannot be
deleted.
**Note:** `SHIFT_DEFINITION_LAST_ACTIVE` means you tried to remove the last active
shift type. Keep at least one.

---

## 9. Printing and templates

### 9.1 Printing settings

1. Open **Admin → Settings → Printing**.
2. Set the 80 mm receipt layout and paper format.
3. Edit the waiting-screen text.
4. Save.

### 9.2 Print templates

1. Open **Admin → Settings → Print Templates**.
2. Choose a document kind.
3. Edit the template in the designer, or duplicate a built-in.
4. Save and preview.
5. Switch the engine only after side-by-side verification.

**Note:** Keep production documents on the verified engine. A template change affects
every future print of that kind.

### 9.3 Print problems

| Code | Action |
| --- | --- |
| `PRINT_NO_PRINTER` | Install or select a printer |
| `PRINT_READER_MISSING` | Reconnect the printer |
| `PRINT_NOT_READY` | Wait and retry |
| `PRINT_SPOOL_FAILED` | Clear the spool queue |
| `PRINT_RAW_FAILED` | Use the PDF path or another printer |

See FAQ §3 for the full list.

---

## 10. Backup and restore

### 10.1 Create a backup

1. Open **Admin → Settings → Backup**.
2. Select **Create backup**.
3. Choose the destination folder.
4. Wait for the confirmation.
5. Copy the file to an external drive or the hospital's backup location.

![Screenshot: Backup card with the Create backup button](screenshots/placeholder.png)

**Note:** The backup is a consistent SQLite copy. Do not copy the live database file
while the app is running.

### 10.2 Restore a backup

1. Confirm you have a current backup of the live data.
2. Open **Admin → Settings → Backup**.
3. Select **Choose backup file**.
4. Select the file.
5. Read **Restore this backup?**
6. Select **Restore database**.
7. Wait for the app to reload.

![Screenshot: Restore confirmation dialog with the safety-backup warning](screenshots/placeholder.png)

A safety copy is created automatically before the restore. Record the restore reason in
the audit notebook.

---

## 11. Audit log

1. Open **Admin → Settings → Audit Log**.
2. Filter by date, user, or action.
3. Read the actor, action, target, and time.
4. Export or print the filtered view when an incident is investigated.

![Screenshot: Audit log with actor, action, and timestamp columns](screenshots/placeholder.png)

The audit log is read-only. Never attempt to edit the database to remove an entry.

---

## 12. Server and LAN

1. Open **Admin → Settings → Server & LAN**.
2. Confirm the **LAN server** is enabled only when phones and reception PCs need it.
3. Confirm the port. The default is 3777.
4. Set the **LAN address** override only when automatic detection is wrong.
5. Use **Phone access** to copy the address for staff devices.
6. Save.

![Screenshot: Server and LAN tab with port, override address, and phone link](screenshots/placeholder.png)

**Note:** `LAN_ONLY` means the request came from outside the hospital network. Join the
hospital LAN or use the desktop app.

**Note:** Never expose the port to the internet.

---

## 13. Owner ops

1. Open **Admin → Owner Dashboard**.
2. The page title is **Owner ops** and refreshes every 15 seconds.
3. Read today's visits, collections, doctor activity, and department counts.
4. Use it for oversight, not for editing. Open the source screen to change anything.

![Screenshot: Owner ops dashboard with live counters](screenshots/placeholder.png)

---

## 14. Reports

1. Open **Finance → Reports**.
2. Choose a report: **Shift close**, **Daily**, **Day Book**, **Monthly**,
   **Payroll summary**, **Payslip**, **Doctor performance**, **Expenses**, or
   **Invoice**.
3. Choose the date or month.
4. Generate the report.
5. Print or save the PDF.

![Screenshot: Reports page with the report type list and date controls](screenshots/placeholder.png)

Reports are generated from posted data. If a report total differs from the day book,
check for an open shift or an unfinalised day before assuming a fault.

---

## 15. Month-end controls

1. Close every shift for the last day of the month.
2. Finalise every day in the month.
3. Record all salary payments.
4. Reconcile pharmacy purchases against supplier invoices.
5. Generate **Monthly**, **Payroll summary**, and **Expenses** reports.
6. Create a backup and store it off the machine.
7. File the signed day-book reports.

![Screenshot: Monthly report with daily breakdown and totals](screenshots/placeholder.png)

---

## 16. Administrative rules

1. One administrator account per person. No shared logins.
2. Create a second administrator before deactivating the first.
3. Never delete a user, staff member, doctor, or visit to fix a mistake.
4. Every reopen, restore, and role change needs a written reason.
5. Keep backups off the machine and test a restore at least once a quarter.
6. Review the audit log weekly.
7. Do not change the LAN port or expose the server without a written decision.

**Hospital manager:** ______
**IT support:** ______
**Backup storage location:** ______

`Contact: ______`
