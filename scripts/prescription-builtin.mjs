// The prescription_a4 template. Patient fields print where they sit; everything
// read-only below them is a style sample that src/shared/lib/prescription lays
// out per section and per medicine row. Empty sections are left out there.
// `showHospitalHeader` is the header toggle: set its content to "true" in the
// designer to print the hospital name (off by default, for letterhead paper).
const REGULAR = "SourceSans";
const SEMIBOLD = "SourceSansSemibold";
const ITALIC = "SourceSansItalic";
const INK = "#111827";
const GRAY = "#6B7280";
const LEFT = 15;
const WIDTH = 180;

const text = (name, x, y, width, height, fontSize, fontName, content, extra = {}) => ({
  name, type: "text", position: { x, y }, width, height, fontSize, fontName, content,
  alignment: "left", verticalAlignment: "top", lineHeight: 1.2, characterSpacing: 0,
  fontColor: INK, ...extra,
});
const fixed = (...args) => ({ ...text(...args), readOnly: true });
const line = (name, x, y, width, color = GRAY) => ({
  name, type: "line", position: { x, y }, width, height: 0.176, color, readOnly: true, content: "",
});
const box = (name, x, y, width, height, extra) => ({
  name, type: "rectangle", position: { x, y }, width, height, borderWidth: 0, borderColor: "",
  color: "", radius: 0, readOnly: true, content: "", ...extra,
});
const gray = { fontColor: GRAY };
const right = { alignment: "right" };
const DASHES = "- ".repeat(142).trim();

const label = (name, x, y, content) => fixed(name, x, y, 20, 4.5, 8, SEMIBOLD, content, gray);
const value = (name, x, y, content) => text(name, x, y, 70, 4.5, 9, REGULAR, content, {
  dynamicFontSize: { min: 6, max: 9, fit: "horizontal" },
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
const HEAD_Y = 97;
const ROW_Y = 103;
const headers = placed.map((column) => fixed(`head${column.key}`, column.x + 1, HEAD_Y, column.width - 2,
  4.5, 8, SEMIBOLD, column.title.toUpperCase(), { ...gray, characterSpacing: 0.3 }));
const cellText = {
  No: [10, REGULAR, "1", gray], Medicine: [10, SEMIBOLD, "Augmentin 625 mg", {}],
  Dosage: [10, REGULAR, "1 tab", {}], Frequency: [10, REGULAR, "1+0+1", {}],
  Duration: [10, REGULAR, "5 days", {}], Notes: [8.5, REGULAR, "After meals", gray],
};
const cells = placed.map((column) => {
  const [size, font, content, extra] = cellText[column.key];
  return fixed(`cell${column.key}`, column.x + 1, ROW_Y + 1.5, column.width - 2, 4.5, size, font, content, extra);
});
const medicineColumn = placed[1];

const schemas = [
  fixed("showHospitalHeader", LEFT, 5, 60, 4, 6, REGULAR, "false", gray),
  fixed("headerName", LEFT, 15, WIDTH, 7, 14, SEMIBOLD, "Bismi Complex Hospital"),
  fixed("headerTagline", LEFT, 22.5, WIDTH, 4, 8, REGULAR, "Prescription", gray),
  line("headerRule", LEFT, 28.5, WIDTH),

  text("rxMeta", 95, 31, 100, 9, 8, REGULAR, "Rx #: 1042 · 02-Dec-2026\nRef: Dr. Ahmed Khan", { ...gray, ...right }),
  label("patientNameLabel", LEFT, 41, "Name"),
  value("patientName", 36, 41, "Muhammad Abdullah"),
  label("patientAgeLabel", LEFT, 46, "Age"),
  value("patientAge", 36, 46, "42 Y"),
  label("patientGenderLabel", LEFT, 51, "Gender"),
  value("patientGender", 36, 51, "Male"),
  label("patientCnicLabel", 110, 41, "CNIC"),
  value("patientCnic", 131, 41, "12345-1234567-1"),
  label("patientPhoneLabel", 110, 46, "Phone"),
  value("patientPhone", 131, 46, "0300-1234567"),
  fixed("dashedRule", LEFT, 57, WIDTH, 3, 7, REGULAR, DASHES, { fontColor: "#9CA3AF" }),

  // Section samples, laid out one under another from `sectionLabel`'s y.
  fixed("sectionLabel", LEFT, 62, WIDTH, 4.5, 8, SEMIBOLD, "CHIEF COMPLAINTS:", { ...gray, characterSpacing: 0.3 }),
  fixed("complaintsText", LEFT, 66.5, WIDTH, 5, 10, REGULAR, "Fever and sore throat for 3 days"),
  fixed("diagnosisText", LEFT, 76, WIDTH, 5.5, 10.5, SEMIBOLD, "Acute pharyngitis"),
  fixed("rxSymbol", LEFT, 87, 14, 9, 18, SEMIBOLD, "℞"),

  ...headers,
  line("headRule", LEFT, HEAD_Y + 5, WIDTH, "#374151"),
  box("rowBand", LEFT, ROW_Y, WIDTH, 7, { color: "#F3F4F6" }),
  ...cells,
  fixed("cellGeneric", medicineColumn.x + 1, ROW_Y + 6, medicineColumn.width - 2, 3.5, 7.5, ITALIC,
    "amoxicillin + clavulanic acid", gray),
  fixed("emptyMedicines", LEFT + 1, ROW_Y + 1.5, WIDTH - 2, 5, 10, ITALIC, "No medications prescribed", gray),
  fixed("listText", LEFT + 2, 140, WIDTH - 2, 4.5, 8.5, REGULAR, "•  CBC\n•  Urine R/E"),
  fixed("adviceText", LEFT, 160, WIDTH, 5, 10, REGULAR, "Plenty of fluids. Paracetamol for fever."),
  box("followUpBox", LEFT, 180, 72, 9.6, { borderWidth: 0.35, borderColor: INK }),
  fixed("followUpText", LEFT + 2.8, 182.3, 66, 5, 10, SEMIBOLD, "Follow-up: 09-Dec-2026"),
  fixed("continuedLabel", LEFT, 15, 120, 4, 8, REGULAR, "Continued from page 1", gray),

  line("signatureLine", 135, 262, 60, INK),
  fixed("signatureName", 115, 263.5, 80, 5, 10, SEMIBOLD, "Dr. Ahmed Khan", right),
  fixed("signaturePmdc", 115, 268.5, 80, 4, 8, REGULAR, "PMDC: 12345-P", { ...right, ...gray }),
  fixed("signatureSpecialty", 115, 272.5, 80, 4, 8, REGULAR, "General Medicine", { ...right, ...gray }),
  fixed("pageFooter", LEFT, 286, WIDTH, 4, 8, REGULAR, "Page 1 of 1 · Generated 02-Dec-2026 10:30",
    { ...gray, alignment: "center" }),
];

const medicine = (medicineName, genericName, dosage, frequency, duration, notes) =>
  ({ medicineName, genericName, dosage, frequency, duration, notes });

export const prescriptionSample = {
  prescriptionId: 1042, visitId: 2210, hospitalName: "Bismi Complex Hospital",
  createdAt: "2026-12-02 05:30:00", patientName: "Muhammad Abdullah", age: "42 Y", gender: "male",
  cnic: "12345-1234567-1", phone: "0300-1234567", doctorName: "Dr. Ahmed Khan",
  doctorSpecialty: "General Medicine", doctorPmdc: "12345-P",
  complaints: "Fever and sore throat for 3 days, mild cough at night.",
  diagnosis: "Acute pharyngitis", followUpOn: "2026-12-09",
  advice: "Drink plenty of warm fluids.\nGargle with salt water three times a day.\nReturn earlier if fever stays above 102 F.",
  investigations: ["CBC", "Urine R/E"],
  items: [
    medicine("Augmentin 625 mg", "amoxicillin + clavulanic acid", "1 tab", "1+0+1", "5 days", "After meals"),
    medicine("Panadol 500 mg", "paracetamol", "2 tab", "SOS", "3 days", "Max 4 a day"),
    medicine("Brufen 400 mg", "ibuprofen", "1 tab", "1+1+1", "3 days", "After meals"),
    medicine("Hydryllin syrup", null, "2 tsp", "0+0+1", "5 days", null),
    medicine("Strepsils", null, "1 lozenge", "When needed", null, null),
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
