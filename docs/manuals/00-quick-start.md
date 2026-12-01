# Quick Start — Bismi Complex Hospital

**Audience:** Every staff member on their first day and every refresher training
**Applies to:** Desktop app and LAN web access
**Read this first:** Yes

This manual gets you from a switched-off computer to a working shift. It does not
replace your role manual; it tells you which manual to open next.

---

## 1. What the system does

Bismi Complex Hospital runs one application for the whole hospital. The same data is
visible from the reception computer, the doctor's desk, the lab bench, the pharmacy
counter, and the administrator's office.

The main areas are:

| Area | What it holds |
| --- | --- |
| Visits & Tokens | Today's visits, queue tokens, patient charges |
| Patients | Patient register with phone, gender, age, CNIC |
| Doctor Queue | The doctor's own waiting list and consultations |
| IV Board | Indoor patients, beds, IV medication records |
| Lab | Lab queue, lab intake, test catalog, results, print approvals |
| Pharmacy | Medicine catalog, stock movements, low stock |
| Finance | Invoices, daily records, expenses, income, payroll, reports |
| Admin | Users, roles, doctors, staff, printing, backup, audit |

The application does not work without an open shift. If no shift is open, the only
screen you see is **Open a shift to continue**.

---

## 2. Before your first shift

Collect the following from the administrator:

1. Your username.
2. Your temporary password.
3. Your role: Admin, Reception, Doctor, Lab, Pharmacy, or Accountant.
4. The name of the computer or LAN address you should use.
5. The hospital's emergency contact sheet.

**Do not share your username or password.** Every action is recorded in the audit log
against your account.

---

## 3. First-time administrator setup

This procedure is performed **once**, on the first launch of a new installation. It
creates the first administrator account. There are no default users.

1. Start the application.
2. The setup screen opens automatically at `/setup`.
3. Enter a **Username**.
4. Enter the administrator's **Full name**.
5. Enter a **Password (min. 8 characters)**.
6. Enter the same password in **Confirm password**.
7. Select **Create administrator**.
8. The application signs you in and opens **Visits** at `/`.

![Screenshot: Setup screen with Username, Full name, Password, and Confirm password fields](screenshots/placeholder.png)

**Note:** If the setup screen does not appear and the login screen appears instead,
an administrator already exists. Ask that administrator for an account.

**Note:** The first administrator can create every other user in **Settings → Users**.

---

## 4. Signing in

1. Open the application or the LAN address given to you.
2. The login screen shows **Welcome back**.
3. Enter your **Username**.
4. Enter your **Password**.
5. Select **Sign in**.
6. The application opens the landing screen for your role.

![Screenshot: Login screen with Username and Password fields and the Sign in button](screenshots/placeholder.png)

### 4.1 If you are on the wrong server

The login screen has a **Change server** link. Use it only when the administrator
tells you the hospital server address has changed.

1. Select **Change server**.
2. Enter the server address supplied by the administrator.
3. Select **Save & reload**.
4. Sign in again.

![Screenshot: Change server dialog with the server address field](screenshots/placeholder.png)

### 4.2 If your password must be changed

1. Sign in with the temporary password.
2. The application opens `/change-password`.
3. Enter your **Current password**.
4. Enter a **New password**.
5. Confirm the new password.
6. Save the form.
7. Sign in again with the new password.

![Screenshot: Change password screen with current, new, and confirm password fields](screenshots/placeholder.png)

### 4.3 Signing out

1. Open the account menu at the bottom of the sidebar.
2. Select **Sign out**.
3. The login screen returns.

Always sign out before leaving a shared computer.

---

## 5. Opening a shift

A shift is the hospital's operating period. Cash totals, tokens, and the day book are
tied to it. Nothing can be issued or charged until a shift is open.

1. Sign in.
2. If no shift is open, the screen shows **Open a shift to continue**.
3. Select the **Shift type**: Morning, Evening, or Night. The list is controlled by the
   administrator in **Settings → Shift Types**.
4. Confirm the **Business date**.
5. Enter the **Opening cash (PKR)** counted in the drawer.
6. Select **Open shift**.
7. The application opens your role's landing screen.

![Screenshot: Open shift gate with Shift type, Business date, and Opening cash fields](screenshots/placeholder.png)

**Note:** The opening cash must match the physical count. Do not type an estimate.

**Note:** Reception closes the shift with a code issued through **Attendance**. Admin
can close a shift without a code. See Reception Manual §9.

---

## 6. Finding your way around

The left sidebar is the main map. Groups appear only for roles that can use them.

| Sidebar group | Screens inside |
| --- | --- |
| Today | Today, Attendance, Duty Roster |
| My Work | My Roster |
| Patients | Patients |
| Visits & Tokens | Visits, Token Queue, Ready to Print |
| Clinical | Doctor Queue, IV Board |
| Lab | Lab Queue, New Lab Patient, Test Catalog, Test Profiles, Print Approvals |
| Pharmacy | Main Pharmacy |
| Finance | Daily Records, Expenses, Income, Payroll, Reports |
| Admin | Owner Dashboard, Settings |

![Screenshot: Expanded sidebar showing the role-specific groups](screenshots/placeholder.png)

**Note:** A group that is missing is not a fault. Your role does not have access to it.

### 6.1 On a phone or small screen

The sidebar becomes a menu button in the top bar. The bottom bar shows the four most
used screens for your role.

1. Tap the menu button to open the full navigation.
2. Tap a group to expand it.
3. Tap a screen name to open it.

![Screenshot: Mobile navigation sheet open over the Today screen](screenshots/placeholder.png)

---

## 7. The daily sequence

Use this sequence every day. Your role manual replaces the detail.

1. **Before opening:** count the cash drawer and check that the printer has paper.
2. **Open the shift:** enter the counted opening cash.
3. **Morning:** reception registers patients and issues tokens; doctors start the
   Doctor Queue; the lab opens the Lab Queue; pharmacy checks low stock.
4. **During the day:** charges are added to visits as services are delivered; lab
   results are recorded; medicines are dispensed.
5. **Before closing:** clear the queue, finish open consultations, print or hand over
   pending slips, and count the cash.
6. **Close the shift:** reception requests a closing code through Attendance; admin
   closes directly. See Reception Manual §9.
7. **After closing:** the day appears in **Daily Records** for finalisation.

---

## 8. Money, statuses, and dates

### 8.1 Money

- All amounts are shown as `Rs 1,234.56`.
- Type rupees, not paisa. The system converts to paisa internally.
- Payment methods are **Cash**, **Card**, **Online**, and **Unpaid**.
- Never write a rupee amount in a notes field when a money field exists.

### 8.2 Visit statuses

| Status | Meaning |
| --- | --- |
| Open | The visit is active and can receive charges |
| Completed | The visit is finished and an invoice number has been issued |
| Cancelled | The visit was cancelled and must not be used |

### 8.3 Token statuses

| Status | Meaning |
| --- | --- |
| Waiting | In the queue, not yet called |
| Called | The doctor has called the patient |
| In consult | The patient is with the doctor |
| Done | The consultation is finished |
| Skipped | The patient did not respond and was passed over |
| Cancelled | The token was withdrawn |

Status names are shown on the queue screen. If a status is not available, the action
is not allowed for that token at that moment.

### 8.4 Dates

- The **business date** is the date the shift is accounting for. It is not always the
  clock date after midnight.
- Reports and daily records use the business date, not the computer date.

---

## 9. Printing

The system prints two kinds of paper:

| Document | Where it is printed | Paper |
| --- | --- | --- |
| Token slip | Token Queue, Visit detail, Ready to Print | 80 mm thermal |
| Invoice | Visit detail, Invoices | 80 mm or half-A4 |
| Lab report | Lab print approvals | A4 |
| Report | Reports | A4 |

1. Confirm the printer is switched on and has paper.
2. Select the print action, for example **Print token slip** or **Print 80mm invoice**.
3. If a preview opens, check the patient name and amount before printing.
4. Collect the printout and hand it to the patient.

![Screenshot: Visit detail with Print token slip and Print 80mm invoice buttons](screenshots/placeholder.png)

**Note:** If printing fails, the error code tells you what to fix. See FAQ §3.

---

## 10. Reading an error message

Errors appear as a red message at the top of the screen or beside the field. The
message contains a plain sentence and, in many cases, a code in capitals.

1. Read the plain sentence first.
2. Note the code, for example `SHIFT_ALREADY_OPEN`.
3. Look up the code in `08-faq.md` §3.
4. Follow the listed action.
5. If the action does not solve it, write down the code, the time, and what you were
   doing, then contact the administrator.

![Screenshot: Error toast showing a message and a code](screenshots/placeholder.png)

**Do not** repeat the same action more than twice. Repeated attempts can create
duplicate records or lock the screen.

---

## 11. Which manual next

| If you are… | Open |
| --- | --- |
| At the front desk | Reception Manual |
| Seeing patients | Doctor Manual |
| In the laboratory | Lab Manual |
| At the pharmacy counter | Pharmacy Manual |
| An administrator or owner | Admin Manual |
| Handling an urgent case | Emergency Procedures |
| Starting or ending a shift | Daily Checklists |
| Stuck on an error | FAQ and Error Codes |

---

## 12. Getting help

Record the following before calling for help:

1. Your username and role.
2. The screen path, for example `/visits/184`.
3. The exact error code and message.
4. The time of the problem.
5. What you expected to happen and what happened instead.

**System administrator:** ______
**Hospital manager:** ______
**IT support:** ______

`Contact: ______`
