// Regenerates the 13 embedded pdfme templates. Keep field names stable:
// features pass data by these keys in shared/lib/pdf.ts.
import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";

import { dayBookA4, invoiceA4, invoiceA5, shiftClosingA4 } from "./finance-builtins.mjs";
import { externalLabA4, payrollSlipA4, payrollSummaryA4 } from "./hr-builtins.mjs";
import { ivSlipTemplate } from "./iv-slip-builtin.mjs";
import { walkinLabReceiptTemplate } from "./walkin-lab-receipt-builtin.mjs";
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

  payroll_slip_a4: payrollSlipA4,

  payroll_summary_a4: payrollSummaryA4,

  iv_order_80mm: ivSlipTemplate,

  walkin_lab_receipt_80mm: walkinLabReceiptTemplate,

  patient_statement_a4: statementTemplate,

  external_lab_a4: externalLabA4,
};

for (const [kind, value] of Object.entries(templates)) {
  writeFileSync(join(out, `${kind}.json`), `${JSON.stringify(value, null, 2)}\n`);
}
console.log(`Wrote ${Object.keys(templates).length} templates to ${out}`);
