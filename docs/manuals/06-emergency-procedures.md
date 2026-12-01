# Emergency Procedures — Bismi Complex Hospital

**Audience:** All staff
**When to use:** Any urgent, unsafe, or out-of-hours situation
**Read first:** Quick Start §5 (opening a shift)

This manual is for emergencies. It does not replace clinical protocols, fire safety
training, or the hospital's emergency plan. The application has no dedicated emergency
module and no automatic priority flag. Staff must act clinically first and use the
application to record what happened.

---

## 1. How to use this manual

1. Treat the patient first. Do not open the application before the patient is safe.
2. Call for help using the phone and the **Call staff** feature.
3. Record the minimum data needed for treatment.
4. Complete the record after the patient is stable.
5. Write an incident note before the end of the shift.

![Screenshot: Emergency contact sheet posted at the reception desk](screenshots/placeholder.png)

`Contact: ______`

---

## 2. Emergency contacts

Fill in every blank and post this page at reception, the doctor's desk, the lab, and the
pharmacy.

| Role | Name | Phone |
| --- | --- | --- |
| Hospital emergency line | ______ | ______ |
| Duty doctor | ______ | ______ |
| Medical superintendent | ______ | ______ |
| Nursing in-charge | ______ | ______ |
| Reception supervisor | ______ | ______ |
| Lab in-charge | ______ | ______ |
| Pharmacy in-charge | ______ | ______ |
| Ambulance / rescue | ______ | ______ |
| Police | ______ | ______ |
| Fire brigade | ______ | ______ |
| Electricity maintenance | ______ | ______ |
| IT support | ______ | ______ |
| Nearest tertiary hospital | ______ | ______ |

![Screenshot: Completed emergency contact sheet in a plastic sleeve](screenshots/placeholder.png)

`Contact: ______`

---

## 3. Universal first response

Use this sequence for any collapsed, bleeding, breathless, or unconscious patient.

1. Shout for help and send someone to call the duty doctor.
2. Check responsiveness, breathing, and circulation.
3. Start the clinical emergency protocol you were trained for.
4. Ask reception to register the patient only when a second staff member is free.
5. Keep the patient's identity documents with the patient.
6. Tell the doctor the patient's name and token as soon as it exists.
7. Do not delay treatment for registration, CNIC, or payment.

![Screenshot: Resuscitation area with emergency equipment and a phone](screenshots/placeholder.png)

`Contact: ______`

---

## 4. Register an emergency patient

Registration can be minimal. A missing CNIC is recorded as a walk-in.

1. Open **Today → Today** or **Visits & Tokens → Visits**.
2. Select **New visit**.
3. In **Patient**, select **Register patient**.
4. Enter the **Name**. If unknown, enter `Unknown emergency` and the time.
5. Enter a **Phone** if a relative can provide one.
6. Tick **No CNIC available (walk-in)**.
7. Enter the **Reason**, for example `Emergency — relative bringing CNIC`.
8. Select **Gender** and enter **Age (years)** if known.
9. Enter known **Allergies** and **Chronic conditions**.
10. Select **Register patient**.
11. Choose the on-duty doctor.
12. Enter `EMERGENCY` in **Reception notes (optional)**.
13. Select **Register & issue token**.
14. Tell the doctor the token number immediately.

![Screenshot: New visit form with the walk-in CNIC reason and EMERGENCY note](screenshots/placeholder.png)

**Note:** If no doctor is on duty, the form blocks registration. Call the duty doctor
and ask them to check in, or ask an administrator to register the visit.

**Note:** `DOCTOR_NOT_ON_DUTY` means the selected doctor is not available. Choose the
doctor who is actually present.

`Contact: ______`

---

## 5. Get the patient seen without the normal wait

The queue is first-in-first-out. There is no emergency priority button. The doctor
must call the emergency patient explicitly.

1. Register the visit and issue the token (see §4).
2. Tell the doctor the token number and the word `EMERGENCY`.
3. Ask the doctor to call that token next from **Clinical → Doctor Queue**.
4. If the doctor is with another patient, ask the doctor to decide whether to interrupt.
5. Record in **Reception notes** why the patient was moved ahead: `EMERGENCY — chest pain`.
6. Do not cancel other patients' tokens to hide the wait; explain the delay if asked.
7. If the doctor cannot come, call the medical superintendent.

![Screenshot: Doctor queue with an emergency token called ahead of the waiting list](screenshots/placeholder.png)

**Note:** `TOKEN_ALREADY_CALLED` means the token is already active. Confirm with the
doctor before calling it again.

`Contact: ______`

---

## 6. Admit the patient to a bed

Admission is recorded on the **IV Board**. Reception, doctors, and administrators can
admit.

1. Open **Clinical → IV Board**.
2. The page title is **Inpatient care**.
3. Select **Admit patient**.
4. Select the **Patient**.
5. Select the **Bed**.
6. Select the **Admitting doctor (optional)**.
7. Link the visit in **Linked visit (optional)** if one exists.
8. Select **Admit**.
9. Confirm the bed is now occupied and the patient appears in the admissions list.

![Screenshot: Admit patient dialog with patient, bed, doctor, and linked visit](screenshots/placeholder.png)

**Note:** If no bed is available, the **Admit patient** button is disabled. Escalate to
the nursing in-charge; do not create a bed just to bypass the block.

**Note:** `SHIFT_HAS_OPEN_VISITS` means the visit cannot be closed yet. Finish the
clinical record first.

`Contact: ______`

---

## 7. Record IV medication and fluids

A doctor records IV medication from the queue. Reception converts a pending IV
recording into an admission.

1. In **My queue**, the doctor selects **Record IV**.
2. Enter the **Medicine**, for example `Normal saline`.
3. Enter the **Dosage**.
4. Enter the **Frequency**.
5. Enter the **Reason / indication**.
6. Select **Record IV**.
7. The recording is flagged for admission.
8. On **IV Board**, find the pending IV admission.
9. Select the convert action.
10. Choose the **Bed**.
11. Add **Admission notes**.
12. Confirm **Convert OPD visit to IPD**.

![Screenshot: Record IV medication dialog and the pending IV admission panel](screenshots/placeholder.png)

**Note:** `IV_RECORDING_REQUIRED` means the admission needs an IV recording first.
Record the medication before converting.

**Note:** Never record a medication that was not given. Record it at the time of
administration, not from memory at the end of the shift.

`Contact: ______`

---

## 8. Call another staff member

Use **Call staff** when you need a doctor, nurse, or colleague urgently and the phone is
not answered.

1. Open the notification bell in the top bar.
2. Select the call action.
3. In **Who**, choose the person or group.
4. Select a quick message, or select **Custom…** and type a short message.
5. Select **Send**.
6. The recipient sees the notification in the bell list.
7. If there is no response within two minutes, phone the person directly.

![Screenshot: Call staff dialog with Who, quick messages, and Send](screenshots/placeholder.png)

**Note:** The quick messages are **Come to room 3**, **Patient ready for labs**, and
**Need help with IV**. Use **Custom…** for anything else.

**Note:** Notifications depend on the LAN server and the recipient being signed in.

`Contact: ______`

---

## 9. Escalate a critical lab result

The application does not page a doctor automatically. The lab must telephone.

1. The lab identifies a critical result.
2. The lab telephones the ordering doctor or the duty doctor immediately.
3. The lab records the result in the order and adds a **Notes** entry with the time of
   the call.
4. The doctor acknowledges the result and records the clinical action.
5. If the doctor cannot be reached, the lab calls the medical superintendent.
6. Reception records the call in the desk notebook.

![Screenshot: Critical lab result with the notes field showing the call time](screenshots/placeholder.png)

**Note:** Do not wait for the report to be printed before making the call.

`Contact: ______`

---

## 10. Power, network, or application failure

### 10.1 Immediate action

1. Switch to the paper emergency register.
2. Record patient name, age, sex, time, complaint, and doctor.
3. Continue clinical care without the application.
4. Call IT support and the supervisor.
5. Do not repeatedly restart the application during a power failure.

### 10.2 When power returns

1. Restart the computer and the application.
2. Sign in and confirm the business date and open shift.
3. Register every paper patient from the emergency register.
4. Add charges and notes for the treatment already given.
5. Write `Entered after power failure — original time HH:MM` in the notes.
6. Attach the paper register page to the shift handover.

![Screenshot: Paper emergency register beside the restored application](screenshots/placeholder.png)

**Note:** If the LAN server is down but the desktop app works, use the desktop app. If
the desktop app is down, use paper until IT confirms recovery.

**Note:** `LAN_ONLY` on a phone means the phone is outside the hospital network.

`Contact: ______`

---

## 11. Fire, evacuation, or security incident

1. Raise the alarm and call the fire brigade or police.
2. Stop using the application.
3. Evacuate patients by the trained route.
4. Take the emergency register and the patient list if it is safe to do so.
5. Assemble at the meeting point and count patients and staff.
6. Do not re-enter the building until the fire officer or police permit it.
7. After the incident, record the event, times, and names in the incident log.

![Screenshot: Evacuation route map and assembly point sign](screenshots/placeholder.png)

**Note:** No data entry is more important than evacuation.

`Contact: ______`

---

## 12. Document and hand over after an incident

1. Write an incident note before the end of the shift.
2. Include date, time, place, patient, staff present, action taken, and outcome.
3. Record the token or visit number if one was created.
4. Note any delay caused by the application, network, or printer.
5. Give the note to the supervisor and the medical superintendent.
6. If a record is wrong, correct it through the proper screen with a reason; do not
   edit the database.
7. File the paper records with the day book.

![Screenshot: Incident note form with time, staff, action, and outcome fields](screenshots/placeholder.png)

**Note:** The audit log records system actions, not clinical decisions. The incident
note is the clinical and operational record.

`Contact: ______`

---

## 13. Emergency stock and equipment check

Perform this check at the start of every shift.

1. Emergency drugs present and in date.
2. Oxygen cylinder pressure adequate.
3. Suction machine working.
4. Defibrillator charged and pads in date.
5. IV fluids and giving sets available.
6. Emergency phone charged and on the desk.
7. Emergency register and pen present.
8. Wheelchair and trolley available.

![Screenshot: Emergency trolley checklist clipped to the trolley](screenshots/placeholder.png)

`Contact: ______`
