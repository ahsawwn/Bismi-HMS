# Lab Manual — Bismi Complex Hospital

**Audience:** Laboratory technicians, lab in-charge
**Landing screen:** `/labs` (sidebar **Lab** → **Lab Queue**)
**You can also use:** New Lab Patient, Test Catalog, Test Profiles, Print Approvals, Lab Queue (read for doctors)
**Read first:** Quick Start §5 (opening a shift)

The lab receives orders from doctors, records results, refuses unsuitable samples, and
releases reports. The lab does not handle money. When a walk-in patient is registered
at the lab desk, the billing handoff goes to reception.

---

## 1. Your role and your screens

Lab staff can:

- Work the lab queue and open orders.
- Record results and result notes.
- Refuse an individual test with a reason.
- Register a walk-in lab patient and send billing to reception.
- Maintain tests and test profiles.
- Approve or reject print requests.
- Read patient and visit information needed for the test.

Lab staff cannot:

- See charges, totals, or invoices.
- Register an ordinary reception visit.
- Change a doctor's clinical notes.
- Delete a visit or patient.
- Finalise the day book.

| Task | Screen | Sidebar path |
| --- | --- | --- |
| Lab queue | `/labs` | Lab → Lab Queue |
| New lab patient | `/labs/intake` | Lab → New Lab Patient |
| Test catalog | `/labs/tests` | Lab → Test Catalog |
| Test profiles | `/labs/profiles` | Lab → Test Profiles |
| Print approvals | `/lab/print-approvals` | Lab → Print Approvals |

![Screenshot: Lab queue showing orders by status](screenshots/placeholder.png)

---

## 2. Start of shift

1. Sign in.
2. Confirm that a shift is open. If the gate appears, call reception; the lab cannot
   open the hospital shift.
3. Open **Lab → Lab Queue**.
4. Check the queue for overnight or urgent orders.
5. Check that the printer has A4 paper and toner.
6. Confirm the analyser and sample area are ready.

![Screenshot: Lab queue at the start of the day with overnight orders](screenshots/placeholder.png)

---

## 3. Working the lab queue

The page title is **Lab queue**. It lists orders with their patient, visit, tests, and
status.

### 3.1 Filter and find an order

1. Search by patient name or order number.
2. Use the status filter to show **Ordered**, **In progress**, **Completed**, or
   **Cancelled** orders.
3. Select a row, or use the row action **Open order**.

![Screenshot: Lab queue with status filter and Open order action](screenshots/placeholder.png)

### 3.2 Order statuses

| Status | Meaning | Who sets it |
| --- | --- | --- |
| Ordered | Received, not yet started | Doctor or intake |
| In progress | Sample being processed | Lab |
| Completed | All reportable tests have results | Lab |
| Cancelled | Order withdrawn | Lab or doctor |

Status names appear with underscores replaced by spaces, for example `in progress`.

---

## 4. Open a lab order

1. In the lab queue, select **Open order**.
2. The dialog title shows **Lab order #<number>**.
3. Read the patient block and the ordered tests.
4. Check the sample type and any lab notes before starting.

![Screenshot: Lab order dialog with patient block and test list](screenshots/placeholder.png)

**Note:** If the order belongs to the wrong patient, stop. Do not record results.
Tell the doctor and reception to correct the order.

---

## 5. Update the order status

1. Open the order.
2. In the **Status** field, choose **ordered**, **in_progress**, **completed**, or
   **cancelled**.
3. Select **Update**.
4. The queue reflects the new status.

![Screenshot: Status selector inside the lab order dialog](screenshots/placeholder.png)

**Note:** Mark **completed** only when every test on the order has a result or a
recorded refusal.

**Note:** `INVALID_TOKEN_TRANSITION` appears when the status change is not allowed
from the current state. Reopen the order and read the current status.

---

## 6. Record a result

Results are recorded per test item. A test can be numeric, textual, or calculated.

### 6.1 Enter a numeric result

1. Open the order.
2. Find the test item.
3. Enter the value in **Result value**.
4. The system compares the value with the reference range and marks it **Low**,
   **Normal**, or **High**.
5. Add **Notes** if the sample quality, method, or context matters.
6. Select **Save result**.

![Screenshot: Result entry with a numeric value, range indicator, and notes](screenshots/placeholder.png)

### 6.2 Enter a choice result

1. Find the test item with predefined choices.
2. Select the result from the **Result value** list.
3. Add **Notes** if needed.
4. Select **Save result**.

### 6.3 Calculated tests

Some tests are calculated from other results. They show a value but cannot be edited.
Do not overwrite a calculated test; correct the source result instead.

### 6.4 Reference ranges

Ranges can depend on gender and age. The system selects the matching range from the
test definition. If the wrong range is applied, stop and tell the lab in-charge; do
not adjust the result to fit the range.

![Screenshot: Result entry showing a reference range selected for age and gender](screenshots/placeholder.png)

### 6.5 Correct a saved result

1. Reopen the order.
2. Change the value.
3. Select **Save result** again.
4. Record the correction in **Notes** with the time and reason.

**Note:** `LAB_RESULT_RECORDED` means the result is already saved and the order can no
longer be changed through the normal status action. Follow the correction procedure
approved by the lab in-charge.

**Note:** `LAB_AUTO_COMPUTED` means the test is calculated. Edit the source tests.

---

## 7. Refuse a test

Refusal is used when the sample is haemolysed, insufficient, mislabelled, or otherwise
unfit. Refusing wipes the result for that item, so the system prevents refusal after a
result is signed.

1. Open the order.
2. Find the test item.
3. Select **Refuse test**.
4. Enter the **Reason for refusal**.
5. Select **Confirm refusal**.
6. The item shows a **Refused** badge and the reason.

![Screenshot: Refuse test control with the reason field and Confirm refusal](screenshots/placeholder.png)

**Note:** `LAB_ALREADY_REFUSED` means the item was already refused. Check the existing
reason.

**Note:** `LAB_ITEM_REFUSED` means the item cannot be edited because it is refused.
A new sample and a new order are required.

**Note:** Tell reception when a test is refused so the patient can be rebooked and the
charge handled.

---

## 8. Send the report and approve printing

### 8.1 Send a completed report

1. Open the completed order.
2. Select **Send report to reception**.
3. The report becomes a print request.
4. Reception sees it in **Ready to Print**.

![Screenshot: Send report to reception button on a completed order](screenshots/placeholder.png)

### 8.2 Approve a print request

1. Open **Lab → Print Approvals**.
2. The page title is **Print approvals**.
3. Find the patient and document.
4. Select **Approve** to release it to reception.
5. Select **Reject** and give a reason if the report must not be printed.

![Screenshot: Print approvals with Approve and Reject actions](screenshots/placeholder.png)

**Note:** `PRINT_REQUEST_NOT_PENDING` means the request was already approved or
rejected. Refresh the list.

**Note:** `PRINT_REQUEST_NOT_APPROVED` means reception tried to print before approval.
Approve it first.

---

## 9. New lab patient (walk-in)

A patient can come directly to the lab without a reception visit. The lab registers the
patient and orders tests, then reception collects payment.

1. Open **Lab → New Lab Patient**.
2. The page title is **New lab patient**.
3. Enter the patient details. Use the same fields as reception: name, phone, CNIC or
   walk-in reason, gender, age, and contact details.
4. Select the tests or a test profile.
5. Enter **Lab notes (optional)**, including priority or sample instructions.
6. Select **Register patient & send to reception**.
7. A confirmation says **Sent to reception** with the visit and order numbers.
8. Select **Open visit** if you need to see the visit record.

![Screenshot: New lab patient form with patient fields, test picker, and notes](screenshots/placeholder.png)

**Note:** No prices are shown at the lab desk. Do not quote a price from memory; send
the patient to reception.

**Note:** The visit is created open. Reception adds the lab charges and completes it.

---

## 10. Test catalog

### 10.1 Add a test

1. Open **Lab → Test Catalog**.
2. Select **New test**.
3. Enter the test name, sample type, unit, and reference ranges.
4. Add age- or gender-specific ranges where needed.
5. Mark the test as calculated and define the formula if it is derived.
6. Save the test.

![Screenshot: New test dialog with name, sample type, unit, and ranges](screenshots/placeholder.png)

### 10.2 Edit a test

1. Open **Test Catalog**.
2. Select **Edit** on the test row.
3. Change the allowed fields.
4. Save.

**Note:** Changing a test does not rewrite results already saved. Existing reports keep
the range that was used at the time.

---

## 11. Test profiles

A profile groups tests that are usually ordered together.

1. Open **Lab → Test Profiles**.
2. Select **New profile**.
3. Enter the profile name.
4. Select the tests in the profile.
5. Save.
6. To change a profile, select **Edit profile**.

![Screenshot: Test profile dialog with grouped tests](screenshots/placeholder.png)

Profiles appear in the doctor's **Order lab tests** dialog and in lab intake.

---

## 12. External labs

The sidebar item **External Labs** is marked as a future screen. It does not open a
working page yet.

Partner laboratories are configured by the administrator in **Settings → External
Labs**. Until the screen is released, record send-out tests in the lab notebook and
enter the result manually when it returns.

![Screenshot: Settings External Labs tab with partner laboratory fields](screenshots/placeholder.png)

---

## 13. End of shift

1. Check that every order is **Completed** or **Cancelled**.
2. Confirm every completed test has a result or a refusal.
3. Send outstanding reports to reception.
4. Confirm the print approvals list is empty or explained.
5. Note any pending samples, broken analysers, or reagent shortages.
6. Give the handover note to the lab in-charge.

![Screenshot: Empty lab queue at the end of shift](screenshots/placeholder.png)

---

## 14. Lab safety and record rules

1. Never enter a result that you did not measure.
2. Never change a patient identity field; ask reception.
3. Label every sample with the patient name, visit number, and time.
4. Record refusals with a real reason, not a blank field.
5. Do not release a report with a missing critical result.
6. Keep the lab notes free of payment information.
7. If two patient records match, report the IDs to the administrator; never merge.

**Lab in-charge:** ______
**Hospital manager:** ______

`Contact: ______`
