# Bismi Complex Hospital — Staff Operation Manuals

**Document set:** Staff operations
**Applies to:** Bismi Complex Hospital desktop app and LAN web access
**Version:** 1.0
**Issued:** December 2026
**Owner:** Hospital administration

This folder contains the printed operating manuals for every role that uses the
hospital system. Each manual is written for the person doing the work at the desk,
not for developers.

---

## 1. How to use this set

1. Find your role in the table below.
2. Read your role manual end to end once, then keep it at your station.
3. Use `07-daily-checklists.md` at the start and end of every shift.
4. Use `08-faq.md` when the screen shows an error or a step does not work.
5. Use `06-emergency-procedures.md` for urgent and out-of-hours situations.

Every procedure is a numbered list. Every procedure is followed by a screenshot
placeholder. The placeholder is a marker only; hospital administration replaces it
with a real screenshot before the manual is printed for staff.

---

## 2. Manual map

| File | Manual | Primary readers |
| --- | --- | --- |
| `00-quick-start.md` | Quick Start | All staff, first day |
| `01-reception-manual.md` | Reception Manual | Reception, front desk |
| `02-doctor-manual.md` | Doctor Manual | Doctors, consulting staff |
| `03-lab-manual.md` | Lab Manual | Lab technicians, lab in-charge |
| `04-pharmacy-manual.md` | Pharmacy Manual | Pharmacy staff |
| `05-admin-manual.md` | Admin Manual | Administrator, owner |
| `06-emergency-procedures.md` | Emergency Procedures | All staff |
| `07-daily-checklists.md` | Daily Checklists | All staff, supervisors |
| `08-faq.md` | FAQ and Error Codes | All staff |
| `INDEX.md` | This index | Supervisors, trainers |

---

## 3. Role-to-manual table

The system has six built-in roles. Custom roles can be created by an administrator,
but every custom role is built on one of the six safety profiles, so the same manual
applies.

| Role | Lands on | Read first | Also read |
| --- | --- | --- | --- |
| Admin | `/` (Visits) | Admin Manual | All manuals |
| Reception | `/queue` (Today) | Reception Manual | Emergency Procedures, Checklists |
| Doctor | `/doctor/queue` (Doctor Queue) | Doctor Manual | Emergency Procedures, Checklists |
| Lab | `/labs` (Lab Queue) | Lab Manual | Emergency Procedures, Checklists |
| Pharmacy | `/pharmacy` (Main Pharmacy) | Pharmacy Manual | Checklists |
| Accountant | `/dashboard` (Dashboard) | Admin Manual §8 (Finance) | Checklists |

---

## 4. Cross-reference convention

Manuals refer to each other by manual name and section number, for example:

- “see Reception Manual §2.3”
- “see Admin Manual §5.1”
- “see FAQ §3 (error codes)”

Section numbers are local to each manual. The number after `§` is the section number
inside that manual, not a page number.

---

## 5. Conventions used in these manuals

| Convention | Meaning |
| --- | --- |
| **Bold label** | The exact text on a button, tab, menu item, or field label |
| `Screen: /path` | The address shown in the browser or the route opened by the sidebar |
| **Note** | Information that prevents a common mistake |
| **Do not** | A prohibited action that breaks a business rule |
| `Contact: ______` | A blank the hospital fills in with a real phone number |
| Screenshot placeholder | A marked image position for a real screenshot |

Money is always displayed as `Rs 1,234.56`. The system stores money in paisa and
shows rupees; staff never type paisa.

---

## 6. Printing this manual set

The source files are Markdown. The print pipeline is in `tools/print-manuals/`.

```powershell
# From the repository root
pwsh tools/print-manuals/build.ps1
```

The script produces print-ready HTML for every manual. If `pandoc` is installed, it
also produces PDFs. Print settings are A4, 2 cm margins, hospital name in the page
header, and page numbers in the footer.

Generated PDFs and HTML are output only. They are not committed to the repository.
Regenerate them whenever a Markdown file changes.

---

## 7. Replacing screenshot placeholders

Every image points to `screenshots/placeholder.png`. To replace one:

1. Capture the screen at 1440 × 900 or larger.
2. Crop out patient identifiers that are not needed for training.
3. Save the image in `docs/manuals/screenshots/` using a descriptive name, for example
   `reception-new-visit.png`.
4. Edit the matching Markdown line and replace `placeholder.png` with the new file name.
5. Rebuild the print output with `tools/print-manuals/build.ps1`.

Do not place real patient data in screenshots. Use a training patient.

---

## 8. Manual maintenance

| Change | Manual to update |
| --- | --- |
| New button or renamed label | The manual for that role |
| New error code | `08-faq.md` error table |
| New settings tab | Admin Manual §4 |
| New role or capability | Admin Manual §3 and this index |
| New emergency contact | Emergency Procedures, all `Contact:` lines |
| New daily duty | `07-daily-checklists.md` |

The manuals must match the running app. If the app and the manual disagree, the app
is correct; report the difference to the administrator and update the manual.

---

## 9. Document control

| Version | Date | Change | Approved by |
| --- | --- | --- | --- |
| 1.0 | December 2026 | First issue for all six roles | ______ |
