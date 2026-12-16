// The prescription_a4 template. Patient fields print where they sit; everything
// read-only below them is a style sample that src/shared/lib/prescription lays
// out per section and per medicine row. Empty sections are left out there.
// `showHospitalHeader` is the header toggle: set its content to "true" in the
// designer to print the hospital name (off by default, for letterhead paper).
import {
  AMBER, AMBER_FILL, GRAY, HAIRLINE, INK, ITALIC, RED, RED_FILL, REGULAR, RULE, SEMIBOLD, STRIPE,
} from "./pdf-style.mjs";

const LEFT = 15;
const WIDTH = 180;
/** Everything below the letterhead reserve moves with this (page 1 starts at 55 mm). */
const DY = 24;

const text = (name, x, y, width, height, fontSize, fontName, content, extra = {}) => ({
  name, type: "text", position: { x, y }, width, height, fontSize, fontName, content,
  alignment: "left", verticalAlignment: "top", lineHeight: 1.2, characterSpacing: 0,
  fontColor: INK, ...extra,
});
const fixed = (...args) => ({ ...text(...args), readOnly: true });
const line = (name, x, y, width, color = GRAY) => ({
  name, type: "line", position: { x, y }, width, height: HAIRLINE, color, readOnly: true, content: "",
});
const box = (name, x, y, width, height, extra) => ({
  name, type: "rectangle", position: { x, y }, width, height, borderWidth: 0, borderColor: "",
  color: "", radius: 0, readOnly: true, content: "", ...extra,
});
const image = (name, x, y, width, height) => ({
  name, type: "image", position: { x, y }, width, height, readOnly: true,
  // A 1x1 transparent PNG, so the element is a valid image even unopened in
  // the designer; the real verification QR overrides it at print time.
  content: "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNk+A8AAQUBAScY42YAAAAASUVORK5CYII=",
});
const gray = { fontColor: GRAY };
const right = { alignment: "right" };

const label = (name, x, y, content) => fixed(name, x, y, 20, 4.5, 8, SEMIBOLD, content, gray);
const value = (name, x, y, content) => text(name, x, y, 70, 4.5, 9.5, REGULAR, content, {
  dynamicFontSize: { min: 6, max: 9.5, fit: "horizontal" },
});

// # | Medicine | Dosage | Frequency | Duration | Notes, filling the 180 mm body.
const columns = [["No", 7, "#"], ["Medicine", 68, "Medicine"], ["Dosage", 22, "Dosage"],
  ["Frequency", 30, "Frequency"], ["Duration", 20, "Duration"], ["Notes", 33, "Notes"]];
let x = LEFT;
const placed = columns.map(([key, width, title]) => {
  const column = { key, x, width, title };
  x += width;
  return column;
});
const HEAD_Y = 97 + DY;
const ROW_Y = 103 + DY;
const headers = placed.map((column) => fixed(`head${column.key}`, column.x + 1, HEAD_Y, column.width - 2,
  4.5, 8, SEMIBOLD, column.title.toUpperCase(), { ...gray, characterSpacing: 0.3 }));
const cellText = {
  No: [9, REGULAR, "1", gray], Medicine: [9, SEMIBOLD, "Augmentin 625 mg", {}],
  Dosage: [9, REGULAR, "1 tab", {}], Frequency: [9, REGULAR, "1+0+1", {}],
  Duration: [9, REGULAR, "5 days", {}], Notes: [8, REGULAR, "After meals", gray],
};
const cells = placed.map((column) => {
  const [size, font, content, extra] = cellText[column.key];
  return fixed(`cell${column.key}`, column.x + 1, ROW_Y + 1.5, column.width - 2, 4.5, size, font, content, extra);
});
const medicineColumn = placed[1];
const notesColumn = placed[5];

const schemas = [
  fixed("showHospitalHeader", LEFT, 5, 60, 4, 6, REGULAR, "false", gray),
  fixed("headerName", LEFT, 15, WIDTH, 7, 14, SEMIBOLD, "Bismi Complex Hospital"),
  fixed("headerTagline", LEFT, 22.5, WIDTH, 4, 8, REGULAR, "Prescription", gray),
  line("headerRule", LEFT, 28.5, WIDTH),

  text("rxMeta", 95, 31 + DY, 100, 9, 8, REGULAR, "Rx #: 1042 · 02-Dec-2026\nRef: Dr. Ahmed Khan", { ...gray, ...right }),
  label("patientNameLabel", LEFT, 41 + DY, "Name"),
  value("patientName", 36, 41 + DY, "Muhammad Abdullah"),
  label("patientAgeLabel", LEFT, 46 + DY, "Age"),
  value("patientAge", 36, 46 + DY, "42 Y"),
  label("patientGenderLabel", LEFT, 51 + DY, "Gender"),
  value("patientGender", 36, 51 + DY, "Male"),
  label("patientCnicLabel", 110, 41 + DY, "CNIC"),
  value("patientCnic", 131, 41 + DY, "12345-1234567-1"),
  label("patientPhoneLabel", 110, 46 + DY, "Phone"),
  value("patientPhone", 131, 46 + DY, "0300-1234567"),

  // Allergies: red-tinted box, shown only when `patients.allergies` is set —
  // never left blank/defaulted to "None" (see PrescriptionPrint).
  box("allergyBox", LEFT, 56 + DY, WIDTH, 6, { borderWidth: HAIRLINE, borderColor: RED, color: RED_FILL }),
  fixed("allergyText", LEFT + 2, 57.2 + DY, WIDTH - 4, 4, 8, SEMIBOLD, "Allergies: Penicillin",
    { fontColor: RED }),
  // Red flags: amber-tinted box, shown only when the consult set `red_flags`
  // for this visit. The always-on generic warning is `footerRedFlagText` below.
  box("redFlagBox", LEFT, 63.5 + DY, WIDTH, 6, { borderWidth: HAIRLINE, borderColor: AMBER, color: AMBER_FILL }),
  fixed("redFlagText", LEFT + 2, 64.7 + DY, WIDTH - 4, 4, 8, SEMIBOLD, "Return immediately if fever above 102 F",
    { fontColor: AMBER }),
  // This visit's vitals: one 8 pt line in a hairline box, above the sections.
  // Left out when the visit has none (or Settings → prescription.show_vitals is off).
  box("vitalsBox", LEFT, 56 + DY, WIDTH, 6, { borderWidth: HAIRLINE, borderColor: RULE }),
  fixed("vitalsText", LEFT + 2, 57.2 + DY, WIDTH - 4, 4, 8, REGULAR,
    "Vitals (10:32 AM) — BP 120/80 · Pulse 76 · Temp 98.6°F · SpO2 98% · Wt 72 kg", gray),
  // Section samples, laid out one under another from `sectionLabel`'s y.
  fixed("sectionLabel", LEFT, 62 + DY, WIDTH, 4.5, 8, SEMIBOLD, "CHIEF COMPLAINTS:", { ...gray, characterSpacing: 0.3 }),
  fixed("complaintsText", LEFT, 66.5 + DY, WIDTH, 5, 9.5, REGULAR, "Fever and sore throat for 3 days"),
  fixed("diagnosisText", LEFT, 76 + DY, WIDTH, 5, 9.5, SEMIBOLD, "Acute pharyngitis"),
  fixed("rxSymbol", LEFT, 87 + DY, 14, 9, 18, SEMIBOLD, "℞"),

  ...headers,
  line("headRule", LEFT, HEAD_Y + 5, WIDTH, RULE),
  box("rowBand", LEFT, ROW_Y, WIDTH, 7, { color: STRIPE }),
  ...cells,
  fixed("cellGeneric", medicineColumn.x + 1, ROW_Y + 6, medicineColumn.width - 2, 3.5, 7.5, ITALIC,
    "amoxicillin + clavulanic acid", gray),
  // Purpose/instructions stack below the Medicine/Notes cells, same as
  // cellGeneric stacks below cellMedicine — never a second table.
  fixed("cellPurpose", medicineColumn.x + 1, ROW_Y + 9.5, medicineColumn.width - 2, 3.5, 7.5, ITALIC,
    "Use: Fever / pain relief", gray),
  fixed("cellInstructions", notesColumn.x + 1, ROW_Y + 6, notesColumn.width - 2, 3.5, 7.5, ITALIC,
    "After meals", gray),
  fixed("emptyMedicines", LEFT + 1, ROW_Y + 1.5, WIDTH - 2, 5, 9.5, ITALIC, "No medications prescribed", gray),
  fixed("listText", LEFT + 2, 140 + DY, WIDTH - 2, 4.5, 9.5, REGULAR, "•  CBC\n•  Urine R/E"),
  fixed("adviceText", LEFT, 160 + DY, WIDTH, 5, 9.5, REGULAR, "Plenty of fluids. Paracetamol for fever."),
  // A light fill, not a border: the design system has no boxes.
  box("followUpBox", LEFT, 180 + DY, 72, 9.6, { color: STRIPE }),
  fixed("followUpText", LEFT + 2.8, 182.3 + DY, 66, 5, 9.5, SEMIBOLD, "Follow-up: 09-Dec-2026"),
  fixed("continuedLabel", LEFT, 15, 120, 4, 8, REGULAR, "Continued from page 1", gray),

  // Anti-forgery verification QR (document_verification::qr), beside the signature on the
  // LAST page only — never on page 1, which is inside the letterhead reserve (CLAUDE.md #19)
  // and likely a printer's unprintable top margin. Left out entirely when the backend could
  // not build one (`drawSignature`, same page-placement rule as the signature itself). Height
  // kept short enough (15, not a full 18) to clear footerRedFlagText (y=278) below it, which
  // (unlike the signature block) prints on every page, including this one.
  image("qrCode", LEFT, 262, 15, 15),
  // Signature: 60 mm, right-aligned block, text under a 0.5 pt line.
  line("signatureLine", 135, 262, 60, RULE),
  fixed("signatureName", 135, 263.5, 60, 5, 9.5, SEMIBOLD, "Dr. Ahmed Khan"),
  fixed("signaturePmdc", 135, 268.5, 60, 4, 8, REGULAR, "PMDC: 12345-P", gray),
  fixed("signatureSpecialty", 135, 272.5, 60, 4, 8, REGULAR, "General Medicine", gray),
  // Always printed, on every page, near the footer: the generic red-flag
  // disclaimer and the validity note. Content: `default_red_flag_text` and
  // "Valid for {valid_days} days from issue · Not valid without doctor's signature".
  fixed("footerRedFlagText", LEFT, 278, WIDTH, 3.5, 7, REGULAR,
    "Return to hospital immediately if symptoms worsen or new symptoms appear.",
    { ...gray, alignment: "center" }),
  fixed("validityFooter", LEFT, 282, WIDTH, 3.5, 7, REGULAR,
    "Valid for 30 days from issue · Not valid without doctor's signature", { ...gray, alignment: "center" }),
  fixed("pageFooter", LEFT, 286, WIDTH, 4, 8, REGULAR, "Page 1 of 1", { ...gray, alignment: "center" }),
];

const medicine = (medicineName, genericName, dosage, frequency, duration, notes, indication, instructions) =>
  ({ medicineName, genericName, dosage, frequency, duration, notes, indication, instructions });

export const prescriptionSample = {
  prescriptionId: 1042, visitId: 2210, hospitalName: "Bismi Complex Hospital",
  createdAt: "2026-12-02 05:30:00", patientName: "Muhammad Abdullah", age: "42 Y", gender: "male",
  cnic: "12345-1234567-1", phone: "0300-1234567", doctorName: "Dr. Ahmed Khan",
  doctorSpecialty: "General Medicine", doctorPmdc: "12345-P",
  complaints: "Fever and sore throat for 3 days, mild cough at night.",
  diagnosis: "Acute pharyngitis", followUpOn: "2026-12-09",
  vitalsLine: "Vitals (10:32 AM) — BP 120/80 · Pulse 76 · Temp 98.6°F · SpO2 98% · Wt 72 kg",
  advice: "Drink plenty of warm fluids.\nGargle with salt water three times a day.\nReturn earlier if fever stays above 102 F.",
  investigations: ["CBC", "Lipid Profile (Profile)"],
  // New in 066: allergy/red-flag boxes, validity footer, verification QR.
  allergies: "Penicillin",
  redFlags: "Return immediately if fever stays above 102 F or rash appears",
  defaultRedFlagText: "Return to hospital immediately if symptoms worsen or new symptoms appear.",
  validDays: 30,
  qrDataUri: "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNk+A8AAQUBAScY42YAAAAASUVORK5CYII=",
  items: [
    medicine("Augmentin 625 mg", "amoxicillin + clavulanic acid", "1 tab", "1+0+1", "5 days", "After meals",
      "Fever / throat infection", "Complete the full course even if symptoms improve"),
    medicine("Panadol 500 mg", "paracetamol", "2 tab", "SOS", "3 days", "Max 4 a day", "Fever / pain", null),
    medicine("Brufen 400 mg", "ibuprofen", "1 tab", "1+1+1", "3 days", "After meals", null, null),
    medicine("Hydryllin syrup", null, "2 tsp", "0+0+1", "5 days", null, null, null),
    medicine("Strepsils", null, "1 lozenge", "When needed", null, null, null, null),
  ],
};

export const prescriptionTemplate = {
  basePdf: { width: 210, height: 297, padding: [15, 15, 15, 15] },
  schemas: [schemas],
  // Designer preview data, in the shape get_prescription_print_data returns.
  // pdfme inputs are text, so the lists travel as JSON.
  sampledata: [{
    ...prescriptionSample,
    investigations: JSON.stringify(prescriptionSample.investigations),
    items: JSON.stringify(prescriptionSample.items),
  }],
};
