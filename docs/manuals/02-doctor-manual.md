# Doctor Manual — Bismi Complex Hospital

**Audience:** Doctors and consulting staff
**Landing screen:** `/doctor/queue` (sidebar **Doctor Queue**)
**You can also use:** Visits (read), Patients (read), IV Board, Lab Queue (read), My Roster
**Read first:** Quick Start §5 (opening a shift)

This manual covers the doctor's desk: calling patients, recording the consultation,
writing prescriptions, ordering lab tests, and recording IV medication. Billing is not
shown to the doctor role; if a fee or total appears anywhere, report it to the
administrator.

---

## 1. Your role and your screens

Doctors can:

- Check in for duty and view their roster.
- See their own token queue.
- Call, recall, and close tokens.
- Record consultations and prescriptions.
- Order lab tests and read lab results.
- View the IV board and record IV medication.
- Read visits and patient records.
- Send prescriptions and documents to the print inbox.

Doctors cannot:

- See charges, invoices, totals, or payment methods.
- Register patients or issue tokens.
- Edit the lab catalog or results.
- Delete visits or patients.
- Close the day book.

| Task | Screen | Sidebar path |
| --- | --- | --- |
| My queue | `/doctor/queue` | Clinical → Doctor Queue |
| Patient record | `/patients/:id` | Patients → Patients |
| Visit detail | `/visits/:id` | Visits & Tokens → Visits |
| IV board | `/ipd` | Clinical → IV Board |
| Lab queue (read) | `/labs` | Lab → Lab Queue |
| My roster | `/my-roster` | My Work → My Roster |

![Screenshot: Doctor landing screen showing My queue and the doctor sidebar](screenshots/placeholder.png)

---

## 2. Starting duty

A doctor must be on duty before reception can assign tokens. If no doctor is on duty,
reception sees **No doctor is on duty** and cannot register patients.

### 2.1 Check in

1. Sign in.
2. Confirm the shift is open. If the gate appears, call reception.
3. In the top bar, select **Check in**.
4. The button changes to **On duty since** with the time.
5. Open **Clinical → Doctor Queue** and confirm your name appears and the queue loads.

![Screenshot: Top bar with Check in and the doctor queue behind it](screenshots/placeholder.png)

**Note:** `ALREADY_CHECKED_IN` means the check-in already exists. Do not repeat it.
**Note:** `NOT_CHECKED_IN` means you tried to check out without checking in.

### 2.2 Check your roster

1. Open **My Work → My Roster**.
2. Confirm today's shift, ward, or duty assignment.
3. Report a missing or wrong assignment to the supervisor before the shift starts.

![Screenshot: My Roster showing the current week and today's duty](screenshots/placeholder.png)

### 2.3 Check out

1. Select **On duty since …** in the top bar.
2. Enter the code issued by reception or another staff member.
3. Select **Check out**.

**Note:** A doctor cannot issue a code to themselves. Ask reception.

---

## 3. My queue

The queue shows only the tokens assigned to you, unless you are an administrator
selecting another doctor.

### 3.1 Read the queue

| Element | Meaning |
| --- | --- |
| Token | The patient's queue number |
| Patient | Patient name |
| Status | Waiting, Called, In consult, Done, Skipped, Cancelled |
| Called | The time the token was called |
| Waiting | Time since the token was issued |

![Screenshot: My queue with waiting and in-consult tokens](screenshots/placeholder.png)

### 3.2 Call the next patient

1. Open **Clinical → Doctor Queue**.
2. Select **Call next**.
3. The next waiting token is called, its status changes to **Called**, and the
   waiting-room display updates.
4. The token appears in the active consultation area.

![Screenshot: Call next button and the called token highlighted](screenshots/placeholder.png)

**Note:** `TOKEN_ALREADY_CALLED` means another desk called the token first. Refresh
the queue and read the current status.

### 3.3 Recall a patient

1. Find the token with status **Called** or **In consult**.
2. Select **Recall**.
3. The token is announced again.

Recall does not create a new token.

### 3.4 Select another doctor's queue

Administrators can view any doctor's queue.

1. Select the doctor field at the top of the queue.
2. Choose the doctor.
3. The queue reloads for that doctor.

Doctors cannot switch to another doctor's queue.

---

## 4. Recording a consultation

### 4.1 Open the consultation

1. In **My queue**, find the token with status **In consult**.
2. Select **Consult** (the table shows **Consultation**).
3. The dialog opens with the title **Consultation — <patient name>**.

![Screenshot: Consultation dialog with patient block and clinical fields](screenshots/placeholder.png)

### 4.2 Read the patient block

The top of the dialog shows the patient's name, age, gender, phone, allergies, chronic
conditions, and the reception notes. These fields are read-only. If the information is
wrong, tell reception; do not edit it here.

### 4.3 Enter the clinical notes

| Field | What to enter |
| --- | --- |
| **Chief complaints (doctor)** | The patient's complaint in their own words |
| **Examination notes** | Examination findings |
| **Diagnosis** | Working or final diagnosis |
| **Advice** | Instructions to the patient |
| **Follow-up** | Tick **Follow-up needed** and choose a date, or use a preset |

Follow-up presets are **Tomorrow**, **In 3 days**, **In 1 week**, **In 2 weeks**, and
**In 1 month**. A date picker is also available.

![Screenshot: Consultation fields with diagnosis and follow-up controls](screenshots/placeholder.png)

### 4.4 Save a draft

1. Select **Save draft**, or press **Ctrl+S**.
2. The footer shows the saved time.
3. The dialog stays open so you can continue.

The consultation also autosaves while you type. A draft is not a completed
consultation.

### 4.5 Complete the consultation

1. Confirm the diagnosis and advice are correct.
2. Select **Complete consult**, or press **Ctrl+Enter**.
3. The consultation is saved and the token can be marked done.

**Note:** `CONSULTATION_COMPLETED` means the consultation is already complete. Open
it read-only and check the content; do not create a second one.

**Note:** If the dialog is locked, the consultation is complete. Use **Close** to
leave it.

![Screenshot: Completed consultation in read-only mode with Close button](screenshots/placeholder.png)

### 4.6 Cancel without saving

1. Select **Cancel**.
2. If the form has unsaved changes, confirm the discard prompt.

A saved draft is not removed by cancel.

---

## 5. Prescriptions

Prescriptions are written from the doctor queue and sent to reception for printing.

### 5.1 Open the prescription form

1. In **My queue**, select **Prescribe** on the patient's row.
2. The prescription dialog opens.
3. The doctor is filled from your login where available. Do not re-enter it.

![Screenshot: Prescription dialog with medicine rows and notes](screenshots/placeholder.png)

### 5.2 Add medicines

1. Select **Add medicine**.
2. Enter the **Medicine name**.
3. Enter the **Dosage**, for example `1-0-1`.
4. Enter the **Frequency**.
5. Enter the **Duration (days)**.
6. Enter **Instructions** if needed.
7. Repeat for every medicine.
8. Remove a row with its remove button if it was added by mistake.

![Screenshot: Prescription medicine row with dosage, frequency, and duration](screenshots/placeholder.png)

### 5.3 Review the notes

When a consultation exists, **Complaints**, **Diagnosis**, and **Advice** are filled
from it and shown read-only. Check them before saving.

### 5.4 Save and send

1. Select **Save prescription**.
2. The prescription record is created for the visit.
3. Select **Send Rx** on the queue row to send the saved prescription to reception.
4. The document appears in reception's **Print inbox**.

**Note:** Do not write a prescription in the consultation Advice field only. Use the
prescription form so pharmacy and reception can read it.

### 5.5 Delete a prescription

Only an administrator can delete a prescription. If a prescription is wrong, write a
corrected one and tell the administrator which record to remove.

---

## 6. Ordering lab tests

1. Open the patient's visit from **Visits** or from **Open visit** in the queue.
2. In the **Labs** card, select **Order lab tests**.
3. Select one or more tests or a test profile.
4. Confirm the order.
5. The order appears in the lab queue.
6. Read results in the same card when the lab releases them.

![Screenshot: Order lab tests dialog with tests and profiles](screenshots/placeholder.png)

**Note:** The doctor role sees clinical results but not lab charges. Do not ask
reception to read amounts into the clinical record.

**Note:** `LAB_RESULT_RECORDED` means the result is already entered. The order can no
longer be changed; speak to the lab in-charge.

---

## 7. IV board and IV medication

The IV board shows indoor patients, beds, and IV recordings.

### 7.1 View the board

1. Open **Clinical → IV Board**.
2. The page title is **Inpatient care**.
3. Use the tabs for admissions, beds, wards, and transfers.
4. Search by patient name or bed number.

![Screenshot: IV Board with admitted patients and bed status](screenshots/placeholder.png)

### 7.2 Record IV medication

1. In **My queue**, select **Record IV** on the patient's row.
2. Enter the **Medicine**, for example `Normal saline`.
3. Enter the **Dosage**.
4. Enter the **Frequency**.
5. Enter the **Reason / indication**.
6. Select **Record IV**.
7. The recording is flagged for admission. Reception converts it to an IPD bed.

![Screenshot: Record IV medication dialog with medicine, dosage, and reason](screenshots/placeholder.png)

**Note:** `IV_RECORDING_REQUIRED` means the action needs an IV recording first. Record
the medication before trying to admit or convert the visit.

**Note:** `DOCTOR_LINK_REQUIRED` means your user account is not linked to a doctor
profile. Ask the administrator to link it in **Settings → Users**.

---

## 8. Finishing the token

1. After the consultation and prescription are complete, select **Mark done**.
2. The token leaves your active list and the patient is counted as seen.

**Note:** **Mark done** is available only for a token with status **In consult**. If
the button is disabled, call the token first.

![Screenshot: Mark done button on an in-consult token](screenshots/placeholder.png)

---

## 9. Printing and documents

Doctors send documents to reception instead of printing at the clinical desk.

1. Complete the prescription or lab order.
2. Select **Send Rx** or the print action for the document.
3. Tell the patient to collect the paper from reception.
4. Reception prints it from **Ready to Print**.

The print inbox carries **Prescription**, **Lab report**, **Invoice**, **Print
packet**, and **Billing handoff** documents.

![Screenshot: Confirmation that a prescription was sent to the print inbox](screenshots/placeholder.png)

---

## 10. End of duty

1. Finish or hand over every token in **In consult**.
2. Mark finished tokens **Mark done**.
3. Tell reception which tokens remain and why.
4. Check out with the code from reception.
5. Record any clinical incident in the handover note.

![Screenshot: Empty doctor queue at the end of duty](screenshots/placeholder.png)

---

## 11. Clinical and privacy rules

1. Never share your login. The audit log records every consultation against your user.
2. Do not leave a consultation open on a shared screen.
3. Do not edit patient identity fields to correct a desk mistake; ask reception.
4. Record allergies and adverse reactions in the patient record, not only in the note.
5. Do not write payment amounts in clinical notes.
6. If a patient's identity is uncertain, stop and confirm with reception before
   prescribing or ordering tests.
7. If you see two records for the same patient, report the IDs to the administrator.
   Never merge records yourself.

**Clinical lead:** ______
**Medical superintendent:** ______

`Contact: ______`
