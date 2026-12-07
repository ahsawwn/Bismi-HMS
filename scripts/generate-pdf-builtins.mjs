// Regenerates the 13 embedded pdfme templates. Keep field names stable:
// features pass data by these keys in shared/lib/pdf.ts.
import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";

import { dayBookA4, invoiceA4, invoiceA5, shiftClosingA4 } from "./finance-builtins.mjs";
import { ivSlipTemplate } from "./iv-slip-builtin.mjs";
import { labReportTemplate } from "./lab-report-builtin.mjs";
import { prescriptionTemplate } from "./prescription-builtin.mjs";
import { statementTemplate } from "./statement-builtin.mjs";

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

  invoice_a4: invoiceA4,

  invoice_a4_half: invoiceA5,

  prescription_a4: prescriptionTemplate,

  lab_report_a4: labReportTemplate,

  day_book_a4: dayBookA4,

  shift_closing_a4: shiftClosingA4,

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

  iv_order_80mm: ivSlipTemplate,

  patient_statement_a4: statementTemplate,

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
