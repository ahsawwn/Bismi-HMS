// Regenerates the 11 embedded pdfme templates. Keep field names stable:
// features pass data by these keys in shared/lib/pdf.ts.
import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const out = join(process.cwd(), "src-tauri/src/pdf_builtins");
mkdirSync(out, { recursive: true });

const text = (name, x, y, width, height, fontSize = 9, extra = {}) => ({
  name, type: "text", position: { x, y }, width, height, fontSize,
  alignment: "left", lineHeight: 1.18, characterSpacing: 0,
  fontColor: "#111827", ...extra,
});
const bold = (name, x, y, width, height, fontSize = 9, extra = {}) =>
  text(name, x, y, width, height, fontSize, extra);
const center = (name, x, y, width, height, fontSize = 9, extra = {}) =>
  text(name, x, y, width, height, fontSize, { alignment: "center", ...extra });
const right = (name, x, y, width, height, fontSize = 9, extra = {}) =>
  text(name, x, y, width, height, fontSize, { alignment: "right", ...extra });
const rect = (name, x, y, width, height, color = "#F3F4F6") => ({
  name, type: "rectangle", position: { x, y }, width, height, color,
});
const image = (name, x, y, width, height) => ({
  name, type: "image", position: { x, y }, width, height,
});
const rule = (name, x, y, width) =>
  text(name, x, y, width, 4, 8, { content: "------------------------------------------------------------", fontColor: "#9CA3AF" });

const template = (width, height, schemas, sampledata) => ({
  basePdf: { width, height, padding: [Math.min(15, Math.max(3, width * 0.04)), Math.min(15, Math.max(3, width * 0.04)), Math.min(15, Math.max(3, width * 0.04)), Math.min(15, Math.max(3, width * 0.04))] },
  schemas: [schemas],
  sampledata: [sampledata],
});

const hospital = {
  hospitalName: "Bismi Complex Hospital",
  hospitalAddress: "Main Road, Pakistan",
  hospitalPhone: "+92 300 0000000",
};
const divider = rule("divider", 3, 30, 74);

const templates = {
  token_80mm: template(80, 200, [
    center("hospitalName", 3, 4, 74, 10, 13, {}),
    center("hospitalAddress", 3, 14, 74, 6, 7),
    center("hospitalPhone", 3, 20, 74, 6, 7),
    divider,
    center("tokenLabel", 3, 35, 74, 8, 9),
    center("tokenNumber", 3, 44, 74, 22, 28, {}),
    center("divider2", 3, 68, 74, 4, 8, { content: "------------------------------------------------------------", fontColor: "#9CA3AF" }),
    text("patientLabel", 3, 76, 30, 6, 7, { fontColor: "#6B7280" }),
    bold("patientName", 3, 83, 74, 10, 11),
    text("doctorLabel", 3, 98, 30, 6, 7, { fontColor: "#6B7280" }),
    bold("doctorName", 3, 105, 74, 9, 10),
    text("visitDate", 3, 118, 74, 7, 8),
    center("footer", 3, 188, 74, 8, 7, { fontColor: "#6B7280" }),
  ], {
    ...hospital, tokenLabel: "TOKEN", tokenNumber: "A-042",
    patientLabel: "PATIENT", patientName: "A very long patient name for wrap testing",
    doctorLabel: "DOCTOR", doctorName: "Dr Ayesha Khan",
    visitDate: "29 Nov 2026, 10:30 AM", footer: "Please keep this slip with you",
  }),

  invoice_80mm: template(80, 260, [
    center("hospitalName", 3, 4, 74, 10, 12, {}),
    center("hospitalAddress", 3, 14, 74, 6, 7),
    center("hospitalPhone", 3, 20, 74, 6, 7),
    divider,
    text("invoiceLabel", 3, 35, 30, 6, 7, { fontColor: "#6B7280" }),
    bold("invoiceNumber", 38, 35, 39, 6, 8, { alignment: "right" }),
    bold("patientName", 3, 44, 74, 9, 10),
    text("doctorName", 3, 54, 74, 7, 8),
    text("visitDate", 3, 62, 74, 7, 8),
    center("divider2", 3, 72, 74, 4, 8, { content: "------------------------------------------------------------", fontColor: "#9CA3AF" }),
    bold("itemsHeader", 3, 78, 38, 6, 8),
    right("itemsAmountHeader", 41, 78, 36, 6, 8),
    text("items", 3, 86, 74, 70, 8),
    text("profileItems", 3, 158, 74, 34, 7, { fontColor: "#4B5563" }),
    center("divider3", 3, 195, 74, 4, 8, { content: "------------------------------------------------------------", fontColor: "#9CA3AF" }),
    text("paidLines", 3, 202, 74, 28, 8),
    bold("totalLabel", 3, 232, 36, 7, 9),
    right("total", 39, 232, 38, 7, 9),
    bold("due", 3, 242, 74, 9, 11, { fontColor: "#B91C1C", alignment: "center" }),
    center("footer", 3, 254, 74, 5, 7, { fontColor: "#6B7280" }),
  ], {
    ...hospital, invoiceLabel: "INVOICE", invoiceNumber: "INV-20261129-001",
    patientName: "Long patient name wrapped safely", doctorName: "Dr Ayesha Khan",
    visitDate: "29 Nov 2026", itemsHeader: "ITEM", itemsAmountHeader: "AMOUNT",
    items: "Consultation ................ Rs 500.00\nCBC (profile) ............... Rs 800.00",
    profileItems: "  HB\n  TLC\n  Platelets", paidLines: "Cash ........................ Rs 500.00\nCard ........................ Rs 300.00",
    totalLabel: "TOTAL", total: "Rs 1,300.00", due: "BALANCE DUE Rs 500.00",
    footer: "Thank you",
  }),

  invoice_a4: template(210, 297, [
    rect("headerBand", 15, 15, 180, 26, "#F8FAFC"),
    image("logo", 18, 18, 20, 20),
    bold("hospitalName", 42, 20, 100, 9, 14),
    text("hospitalAddress", 42, 30, 100, 6, 8),
    text("hospitalPhone", 42, 37, 100, 6, 8),
    right("invoiceLabel", 140, 20, 52, 7, 9, { fontColor: "#6B7280" }),
    right("invoiceNumber", 140, 28, 52, 9, 11, {}),
    right("visitDate", 140, 38, 52, 6, 8),
    text("patientLabel", 15, 50, 40, 6, 8, { fontColor: "#6B7280" }),
    bold("patientName", 15, 57, 90, 8, 10),
    text("doctorLabel", 110, 50, 40, 6, 8, { fontColor: "#6B7280" }),
    bold("doctorName", 110, 57, 85, 8, 10),
    text("itemsHeader", 15, 72, 90, 7, 9, {}),
    right("itemsAmountHeader", 110, 72, 85, 7, 9, {}),
    text("items", 15, 81, 180, 130, 9),
    text("profileItems", 15, 212, 180, 24, 8, { fontColor: "#4B5563" }),
    text("paidLines", 15, 239, 110, 22, 9),
    bold("totalLabel", 130, 239, 30, 7, 9),
    right("total", 160, 239, 35, 7, 10),
    bold("due", 130, 248, 65, 9, 11, { alignment: "right", fontColor: "#B91C1C" }),
    center("footer", 15, 278, 180, 6, 7, { fontColor: "#6B7280" }),
    center("signature", 140, 262, 55, 6, 8),
  ], {
    ...hospital, invoiceLabel: "INVOICE", invoiceNumber: "INV-20261129-001",
    visitDate: "29 Nov 2026", patientLabel: "PATIENT", patientName: "Ayesha Bint Karim",
    doctorLabel: "DOCTOR", doctorName: "Dr Naveed Ahmed", itemsHeader: "DESCRIPTION",
    itemsAmountHeader: "AMOUNT", items: "Consultation .................................. Rs 500.00\nCBC profile .................................... Rs 800.00\nVitamin D ...................................... Rs 1,200.00",
    profileItems: "CBC includes HB, TLC, Platelets and differential.",
    paidLines: "Cash ........................................... Rs 1,000.00\nCard ........................................... Rs 500.00",
    totalLabel: "TOTAL", total: "Rs 2,500.00", due: "BALANCE DUE Rs 1,000.00",
    footer: "Bismi Complex Hospital — patient copy", signature: "Authorised signature",
  }),

  invoice_a4_half: template(148, 210, [
    bold("hospitalName", 10, 10, 90, 9, 12),
    text("hospitalAddress", 10, 19, 90, 6, 7),
    text("hospitalPhone", 10, 26, 90, 6, 7),
    right("invoiceNumber", 95, 10, 43, 8, 9, {}),
    right("visitDate", 95, 19, 43, 6, 7),
    center("divider", 10, 35, 128, 4, 8, { content: "----------------------------------------------------------------", fontColor: "#9CA3AF" }),
    bold("patientName", 10, 43, 128, 8, 10),
    text("doctorName", 10, 52, 128, 7, 8),
    text("items", 10, 64, 128, 90, 8),
    text("paidLines", 10, 157, 128, 20, 8),
    right("total", 80, 178, 58, 8, 10, {}),
    bold("due", 10, 188, 128, 9, 10, { alignment: "center", fontColor: "#B91C1C" }),
    center("footer", 10, 202, 128, 5, 7, { fontColor: "#6B7280" }),
  ], {
    ...hospital, invoiceNumber: "INV-20261129-001", visitDate: "29 Nov 2026",
    patientName: "Ayesha Bint Karim", doctorName: "Dr Naveed Ahmed",
    items: "Consultation ............................. Rs 500.00\nCBC profile ............................... Rs 800.00\nVitamin D ................................. Rs 1,200.00",
    paidLines: "Cash Rs 1,000.00 · Card Rs 500.00", total: "Rs 2,500.00",
    due: "BALANCE DUE Rs 1,000.00", footer: "Patient copy",
  }),

  prescription_a4: template(210, 297, [
    rect("headerBand", 15, 15, 180, 30, "#F8FAFC"),
    image("logo", 18, 18, 22, 22),
    bold("hospitalName", 45, 20, 110, 10, 15),
    text("hospitalAddress", 45, 31, 110, 6, 8),
    text("hospitalPhone", 45, 38, 110, 6, 8),
    right("reportLabel", 145, 21, 45, 7, 9, { fontColor: "#6B7280" }),
    right("prescriptionDate", 145, 30, 45, 7, 9, {}),
    rect("patientBox", 15, 52, 180, 26, "#FFFFFF"),
    text("patientLabel", 20, 55, 40, 6, 8, { fontColor: "#6B7280" }),
    bold("patientName", 20, 62, 100, 8, 11),
    text("patientMeta", 120, 62, 70, 8, 8, { alignment: "right" }),
    rect("doctorBox", 15, 82, 180, 26, "#FFFFFF"),
    text("doctorLabel", 20, 85, 40, 6, 8, { fontColor: "#6B7280" }),
    bold("doctorName", 20, 92, 110, 8, 11),
    text("doctorMeta", 130, 92, 60, 8, 8, { alignment: "right" }),
    bold("diagnosisLabel", 15, 116, 60, 7, 9),
    text("diagnosis", 15, 124, 180, 12, 9),
    center("rx", 15, 141, 180, 16, 22, {}),
    text("rxItems", 15, 160, 180, 68, 9),
    bold("adviceLabel", 15, 233, 60, 7, 9),
    text("advice", 15, 241, 180, 14, 8),
    text("followUp", 15, 257, 120, 7, 8, { fontColor: "#4B5563" }),
    center("signature", 145, 268, 50, 7, 8),
  ], {
    ...hospital, reportLabel: "PRESCRIPTION", prescriptionDate: "29 Nov 2026",
    patientLabel: "PATIENT", patientName: "Ayesha Bint Karim", patientMeta: "Age 32 · CNIC 12345-1234567-1",
    doctorLabel: "CONSULTANT", doctorName: "Dr Naveed Ahmed", doctorMeta: "MBBS, FCPS (Medicine)",
    diagnosisLabel: "DIAGNOSIS", diagnosis: "Upper respiratory tract infection",
    rx: "℞", rxItems: "1. Amoxicillin 500mg — 1 capsule three times a day for 7 days\n2. Paracetamol 500mg — 1 tablet as needed\n3. Vitamin C 1000mg — once daily for 10 days",
    adviceLabel: "ADVICE", advice: "Take medicines after food. Drink plenty of fluids. Return if fever persists.",
    followUp: "Follow up after 7 days.", signature: "Doctor's signature",
  }),

  lab_report_a4: template(210, 297, [
    rect("headerBand", 15, 15, 180, 26, "#F8FAFC"),
    bold("hospitalName", 18, 19, 120, 9, 14),
    text("hospitalAddress", 18, 29, 120, 6, 8),
    text("hospitalPhone", 18, 36, 120, 6, 8),
    right("reportLabel", 140, 20, 50, 7, 9, { fontColor: "#6B7280" }),
    right("reportDate", 140, 29, 50, 7, 9, {}),
    bold("patientName", 15, 50, 110, 8, 11),
    text("patientMeta", 125, 50, 70, 8, 8, { alignment: "right" }),
    text("doctorName", 15, 60, 180, 7, 8),
    center("divider", 15, 70, 180, 4, 8, { content: "------------------------------------------------------------------------", fontColor: "#9CA3AF" }),
    bold("category", 15, 78, 180, 8, 10),
    bold("testHeader", 15, 89, 55, 7, 8),
    bold("resultHeader", 70, 89, 35, 7, 8, { alignment: "right" }),
    bold("unitHeader", 108, 89, 28, 7, 8),
    bold("refHeader", 139, 89, 38, 7, 8),
    bold("flagHeader", 180, 89, 15, 7, 8, { alignment: "right" }),
    text("tests", 15, 98, 55, 92, 8),
    right("results", 70, 98, 35, 92, 8),
    text("units", 108, 98, 28, 92, 8),
    text("refRanges", 139, 98, 38, 92, 7),
    right("flags", 180, 98, 15, 92, 8),
    image("trend_chart_HB", 15, 194, 80, 38),
    text("trendCaption", 100, 205, 95, 12, 8, { fontColor: "#4B5563" }),
    center("signature", 145, 272, 50, 7, 8),
    center("footer", 15, 282, 180, 6, 7, { fontColor: "#6B7280" }),
  ], {
    ...hospital, reportLabel: "LAB REPORT", reportDate: "29 Nov 2026",
    patientName: "Ayesha Bint Karim", patientMeta: "Age 32 · MRN 0042",
    doctorName: "Referred by Dr Naveed Ahmed", category: "HAEMATOLOGY",
    testHeader: "TEST", resultHeader: "RESULT", unitHeader: "UNIT", refHeader: "REF RANGE", flagHeader: "FLAG",
    tests: "Haemoglobin\nTLC\nPlatelets", results: "9.4\n7,800\n240,000", units: "g/dL\n/µL\n/µL",
    refRanges: "12.0-15.5\n4,000-11,000\n150,000-400,000", flags: "LOW\n-\n-",
    trendCaption: "6-month Hb trend. Green band = reference range.",
    signature: "Lab consultant", footer: "Results relate only to the sample received",
  }),

  day_book_a4: template(210, 297, [
    bold("hospitalName", 15, 15, 120, 9, 14),
    right("reportLabel", 140, 16, 55, 7, 9, { fontColor: "#6B7280" }),
    right("businessDate", 140, 25, 55, 8, 10, {}),
    rect("summaryBox", 15, 42, 180, 38, "#F8FAFC"),
    text("summary", 22, 48, 166, 28, 9),
    bold("rowsHeader", 15, 88, 180, 7, 9),
    text("rows", 15, 98, 180, 150, 8),
    bold("totals", 15, 252, 180, 10, 10, { alignment: "right" }),
    center("signature", 145, 272, 50, 7, 8),
  ], {
    ...hospital, reportLabel: "DAY BOOK", businessDate: "29 Nov 2026",
    summary: "Opening Rs 10,000.00   + Income Rs 45,000.00   − Expenses Rs 12,500.00   − Payroll Rs 8,000.00   = Closing Rs 34,500.00",
    rowsHeader: "SHIFT / VOUCHER DETAILS",
    rows: "Morning — opening Rs 10,000.00\nInvoice INV-20261129-001 — Rs 2,500.00\nExpense — electricity Rs 1,200.00",
    totals: "Balanced", signature: "Duty manager",
  }),

  shift_closing_a4: template(210, 297, [
    bold("hospitalName", 15, 15, 120, 9, 14),
    right("reportLabel", 140, 16, 55, 7, 9, { fontColor: "#6B7280" }),
    right("shiftMeta", 140, 25, 55, 8, 9, {}),
    rect("summaryBox", 15, 42, 180, 48, "#F8FAFC"),
    text("summary", 22, 48, 166, 38, 9),
    bold("rowsHeader", 15, 98, 180, 7, 9),
    text("rows", 15, 108, 180, 130, 8),
    bold("totals", 15, 244, 180, 10, 10, { alignment: "right" }),
    center("signature", 145, 272, 50, 7, 8),
  ], {
    ...hospital, reportLabel: "SHIFT CLOSING", shiftMeta: "Morning · 29 Nov 2026",
    summary: "Opening cash Rs 10,000.00\nActual cash Rs 34,500.00\nVariance Rs 0.00",
    rowsHeader: "COLLECTIONS AND EXPENSES",
    rows: "Token A-042 — Rs 500.00\nInvoice INV-20261129-001 — Rs 2,500.00\nExpense — stationary Rs 350.00",
    totals: "Counted and verified", signature: "Shift in-charge",
  }),

  payroll_slip_a4: template(210, 297, [
    bold("hospitalName", 15, 15, 120, 9, 14),
    right("reportLabel", 140, 16, 55, 7, 9, { fontColor: "#6B7280" }),
    right("month", 140, 25, 55, 8, 9, {}),
    rect("staffBox", 15, 42, 180, 34, "#F8FAFC"),
    bold("staffName", 22, 48, 110, 9, 11),
    text("staffMeta", 22, 59, 160, 8, 8),
    bold("earningsHeader", 15, 86, 80, 7, 9),
    bold("deductionsHeader", 115, 86, 80, 7, 9),
    text("earnings", 15, 96, 80, 100, 9),
    text("deductions", 115, 96, 80, 100, 9),
    bold("netLabel", 15, 205, 80, 8, 10),
    right("netPay", 100, 205, 95, 9, 13, {}),
    text("notes", 15, 222, 180, 20, 8),
    center("signature", 145, 272, 50, 7, 8),
  ], {
    ...hospital, reportLabel: "PAYSLIP", month: "November 2026",
    staffName: "Fatima Zahra", staffMeta: "Nurse · Employee ID 012",
    earningsHeader: "EARNINGS", deductionsHeader: "DEDUCTIONS",
    earnings: "Basic salary ...... Rs 45,000.00\nAllowance ......... Rs 5,000.00",
    deductions: "Provident fund .... Rs 2,000.00\nAdvance ........... Rs 1,500.00",
    netLabel: "NET PAY", netPay: "Rs 46,500.00",
    notes: "Payment made by bank transfer.", signature: "Authorised signatory",
  }),

  payroll_summary_a4: template(210, 297, [
    bold("hospitalName", 15, 15, 120, 9, 14),
    right("reportLabel", 140, 16, 55, 7, 9, { fontColor: "#6B7280" }),
    right("month", 140, 25, 55, 8, 9, {}),
    bold("tableHeader", 15, 44, 180, 7, 9),
    text("rows", 15, 54, 180, 180, 8),
    bold("totals", 15, 240, 180, 10, 10, { alignment: "right" }),
    center("signature", 145, 272, 50, 7, 8),
  ], {
    ...hospital, reportLabel: "PAYROLL SUMMARY", month: "November 2026",
    tableHeader: "STAFF / EARNINGS / DEDUCTIONS / NET",
    rows: "Fatima Zahra ........ Rs 50,000 / Rs 3,500 / Rs 46,500\nAhmed Raza .......... Rs 42,000 / Rs 2,000 / Rs 40,000\nSana Iqbal .......... Rs 38,000 / Rs 1,800 / Rs 36,200",
    totals: "Gross Rs 130,000 · Deductions Rs 7,300 · Net Rs 122,700",
    signature: "Finance officer",
  }),

  external_lab_a4: template(210, 297, [
    bold("hospitalName", 15, 15, 120, 9, 14),
    right("reportLabel", 140, 16, 55, 7, 9, { fontColor: "#6B7280" }),
    right("reportDate", 140, 25, 55, 8, 9, {}),
    bold("patientName", 15, 45, 110, 8, 11),
    text("patientMeta", 125, 45, 70, 8, 8, { alignment: "right" }),
    text("referredBy", 15, 56, 180, 7, 8),
    center("divider", 15, 67, 180, 4, 8, { content: "------------------------------------------------------------------------", fontColor: "#9CA3AF" }),
    bold("testHeader", 15, 76, 90, 7, 9),
    bold("resultHeader", 110, 76, 45, 7, 9, { alignment: "right" }),
    bold("refHeader", 160, 76, 35, 7, 9),
    text("tests", 15, 86, 90, 130, 8),
    right("results", 110, 86, 45, 130, 8),
    text("refRanges", 160, 86, 35, 130, 7),
    text("summary", 15, 222, 180, 24, 9),
    center("signature", 145, 272, 50, 7, 8),
  ], {
    ...hospital, reportLabel: "EXTERNAL LAB", reportDate: "29 Nov 2026",
    patientName: "Ayesha Bint Karim", patientMeta: "Age 32 · MRN 0042",
    referredBy: "Referred by Dr Naveed Ahmed", testHeader: "TEST", resultHeader: "RESULT", refHeader: "REF RANGE",
    tests: "Thyroid profile\nT3\nT4\nTSH", results: "1.2 ng/mL\n9.8 µg/dL\n3.1 mIU/L",
    refRanges: "0.8-2.0\n5.0-12.0\n0.4-4.0", summary: "Within normal limits.",
    signature: "Lab consultant",
  }),
};

for (const [kind, value] of Object.entries(templates)) {
  writeFileSync(join(out, `${kind}.json`), `${JSON.stringify(value, null, 2)}\n`);
}
console.log(`Wrote ${Object.keys(templates).length} templates to ${out}`);
