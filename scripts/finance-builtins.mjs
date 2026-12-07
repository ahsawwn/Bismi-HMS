// Financial pdfme templates: invoice (A4 and A5), day book, shift closing.
// docs/pdf-design-system.md; field names are the ones features already send.
import {
  LEFT, RIGHT, TOP, WIDTH, a4, fixed, label, line, rightValue, rows, section, signature,
  tableHead, text, title, value,
} from "./a4-builtins.mjs";
import { GRAY, REGULAR, SEMIBOLD, SIZE } from "./pdf-style.mjs";

const right = { alignment: "right" };
const strong = { fontName: SEMIBOLD };

export const invoiceA4 = a4([
  title("invoiceLabel"),
  rightValue("invoiceNumber", TOP + 1, 80, strong),
  rightValue("visitDate", TOP + 6, 80, { fontSize: SIZE.small, fontColor: GRAY }),
  label("patientLabel", LEFT, TOP + 15),
  value("patientName", LEFT, TOP + 19.5, 90),
  label("doctorLabel", 110, TOP + 15),
  value("doctorName", 110, TOP + 19.5, 85),
  ...tableHead("items", TOP + 31, "itemsHeader", "itemsAmountHeader"),
  ...rows("items", "itemAmounts", TOP + 37, 118),
  text("profileItems", LEFT + 1.5, 213, WIDTH - 3, 18, SIZE.small, REGULAR, { fontColor: GRAY }),
  ...rows("paidLines", "paidAmounts", 233, 16),
  value("totalLabel", RIGHT - 80, 250, 40, 5, strong),
  rightValue("total", 250, 40, strong),
  rightValue("due", 256, 100, { ...strong, fontSize: SIZE.section }),
  ...signature("signature", 270),
], {
  invoiceLabel: "Invoice", invoiceNumber: "INV-20261129-001", visitDate: "29-Nov-2026",
  patientLabel: "PATIENT", patientName: "Ayesha Bint Karim", doctorLabel: "DOCTOR", doctorName: "Dr Naveed Ahmed",
  itemsHeader: "DESCRIPTION", itemsAmountHeader: "AMOUNT",
  items: "Consultation\nCBC profile\nVitamin D", itemAmounts: "Rs. 500.00\nRs. 800.00\nRs. 1,200.00",
  profileItems: "CBC includes HB, TLC, Platelets and differential.",
  paidLines: "Paid · Cash\nPaid · Card", paidAmounts: "Rs. 1,000.00\nRs. 500.00",
  totalLabel: "Total", total: "Rs. 2,500.00", due: "BALANCE DUE Rs. 1,000.00", signature: "Authorised signature",
});

// A5 is not on letterhead: 12 mm margins and the hospital name in 8 pt gray.
const A5L = 12;
const A5R = 136;
export const invoiceA5 = {
  basePdf: {
    width: 148, height: 210, padding: [12, 12, 12, 12],
    staticSchema: [fixed("pageNumber", A5L, 201, 124, 4, SIZE.small, REGULAR,
      "Page {currentPage} of {totalPages}", { alignment: "center", fontColor: GRAY })],
  },
  schemas: [[
    text("hospitalName", A5L, 12, 124, 4, SIZE.small, REGULAR, { alignment: "center", fontColor: GRAY }),
    fixed("invoiceTitle", A5L, 18, 60, 8, SIZE.title, "SourceSansBold", "Invoice"),
    value("invoiceNumber", A5R - 60, 19, 60, 5, { ...right, ...strong }),
    value("visitDate", A5R - 60, 24, 60, 4, { ...right, fontSize: SIZE.small, fontColor: GRAY }),
    value("patientName", A5L, 32, 124, 5, strong),
    value("doctorName", A5L, 37, 124, 5, { fontColor: GRAY, fontSize: SIZE.small }),
    fixed("itemsHead", A5L + 1.5, 46, 60, 4, SIZE.small, SEMIBOLD, "DESCRIPTION", { fontColor: GRAY, characterSpacing: 0.3 }),
    fixed("amountHead", A5R - 41.5, 46, 40, 4, SIZE.small, SEMIBOLD, "AMOUNT", { fontColor: GRAY, characterSpacing: 0.3, ...right }),
    line("itemsHeadRule", A5L, 51, 124),
    ...rows("items", "itemAmounts", 52, 100, A5L, A5R, 38),
    ...rows("paidLines", "paidAmounts", 156, 16, A5L, A5R, 38),
    rightValue("total", 174, 60, strong),
    value("due", A5R - 100, 180, 100, 6, { ...right, ...strong, fontSize: SIZE.section }),
  ]],
  sampledata: [{
    hospitalName: "Bismi Complex Hospital", invoiceNumber: "INV-20261129-001", visitDate: "29-Nov-2026",
    patientName: "Ayesha Bint Karim", doctorName: "Dr Naveed Ahmed",
    items: "Consultation\nCBC profile\nVitamin D", itemAmounts: "Rs. 500.00\nRs. 800.00\nRs. 1,200.00",
    paidLines: "Paid · Cash\nPaid · Card", paidAmounts: "Rs. 1,000.00\nRs. 500.00",
    total: "Total Rs. 2,500.00", due: "BALANCE DUE Rs. 1,000.00",
  }],
};
// rightValue is A4-wide; on A5 the total sits against the A5 margin.
invoiceA5.schemas[0].find((s) => s.name === "total").position.x = A5R - 60;

/** Day book and shift closing share one shape: summary, then a ledger. */
const ledger = (labelName, metaName, summaryHeight, sample) => a4([
  title("reportLabel"),
  rightValue(metaName, TOP + 1, 80, strong),
  ...rows("summary", "summaryAmounts", TOP + 13, summaryHeight),
  section("rowsHeader", LEFT, TOP + 17 + summaryHeight),
  ...tableHead("rows", TOP + 25 + summaryHeight, "rowsLabel", "rowsAmountLabel"),
  ...rows("rows", "rowAmounts", TOP + 31 + summaryHeight, 240 - (TOP + 31 + summaryHeight)),
  rightValue("totals", 244, 120, strong),
  ...signature("signature"),
], sample);

export const dayBookA4 = ledger("reportLabel", "businessDate", 36, {
  reportLabel: "Day Book", businessDate: "29-Nov-2026",
  summary: "Opening balance\n+ Income\n− Expenses\n− Payroll\nClosing balance",
  summaryAmounts: "Rs. 10,000.00\nRs. 45,000.00\nRs. 12,500.00\nRs. 8,000.00\nRs. 34,500.00",
  rowsHeader: "SHIFT / VOUCHER DETAILS", rowsLabel: "ENTRY", rowsAmountLabel: "AMOUNT",
  rows: "Morning — opening\nInvoice INV-20261129-001\nExpense — electricity",
  rowAmounts: "Rs. 10,000.00\nRs. 2,500.00\nRs. 1,200.00",
  totals: "Balanced", signature: "Duty manager",
});

export const shiftClosingA4 = ledger("reportLabel", "shiftMeta", 26, {
  reportLabel: "Shift closing", shiftMeta: "Morning · 29-Nov-2026",
  summary: "Opening cash\nExpected cash\nCounted cash\nVariance",
  summaryAmounts: "Rs. 10,000.00\nRs. 34,500.00\nRs. 34,500.00\nRs. 0.00",
  rowsHeader: "COLLECTIONS AND EXPENSES", rowsLabel: "ENTRY", rowsAmountLabel: "AMOUNT",
  rows: "Token A-042\nInvoice INV-20261129-001\nExpense — stationery",
  rowAmounts: "Rs. 500.00\nRs. 2,500.00\nRs. 350.00",
  totals: "Counted and verified", signature: "Shift in-charge",
});
