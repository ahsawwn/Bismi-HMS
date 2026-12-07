// HR and admin pdfme templates: payslip, payroll summary, external lab.
// docs/pdf-design-system.md; field names are the ones features already send.
import {
  LEFT, RIGHT, TOP, WIDTH, a4, label, line, rightValue, rows, section, signature, tableHead, text, title, value,
} from "./a4-builtins.mjs";
import { GRAY, REGULAR, SEMIBOLD, SIZE } from "./pdf-style.mjs";

const strong = { fontName: SEMIBOLD };
const right = { alignment: "right" };

export const payrollSlipA4 = a4([
  title("reportLabel"),
  rightValue("month", TOP + 1, 80, strong),
  label("staffLabel", LEFT, TOP + 15),
  value("staffName", LEFT, TOP + 19.5, 110, 5, strong),
  value("staffMeta", LEFT, TOP + 25, 160, 5, { fontColor: GRAY, fontSize: SIZE.small }),
  section("earningsHeader", LEFT, TOP + 37, 85),
  section("deductionsHeader", 110, TOP + 37, 85),
  ...rows("earnings", "earningAmounts", TOP + 45, 90, LEFT, 100, 35),
  ...rows("deductions", "deductionAmounts", TOP + 45, 90, 110, RIGHT, 35),
  value("netLabel", LEFT + 1.5, 200, 80, 6, { ...strong, fontSize: SIZE.section }),
  rightValue("netPay", 200, 80, { ...strong, fontSize: SIZE.section }),
  text("notes", LEFT + 1.5, 212, WIDTH - 3, 16, SIZE.small, REGULAR, { fontColor: GRAY }),
  ...signature("signature"),
], {
  reportLabel: "Payslip", month: "November 2026", staffLabel: "STAFF",
  staffName: "Fatima Zahra", staffMeta: "Nurse · Employee ID 012",
  earningsHeader: "EARNINGS", deductionsHeader: "DEDUCTIONS",
  earnings: "Basic salary\nAllowance", earningAmounts: "Rs. 45,000.00\nRs. 5,000.00",
  deductions: "Provident fund\nAdvance", deductionAmounts: "Rs. 2,000.00\nRs. 1,500.00",
  netLabel: "Net pay", netPay: "Rs. 46,500.00",
  notes: "Payment made by bank transfer.", signature: "Authorised signatory",
});

export const payrollSummaryA4 = a4([
  title("reportLabel"),
  rightValue("month", TOP + 1, 80, strong),
  ...tableHead("table", TOP + 14, "tableHeader", "netHeader"),
  ...rows("rows", "rowAmounts", TOP + 20, 230 - (TOP + 20)),
  rightValue("totals", 234, 150, strong),
  ...signature("signature"),
], {
  reportLabel: "Payroll summary", month: "November 2026",
  tableHeader: "STAFF", netHeader: "NET",
  rows: "Fatima Zahra\nAhmed Raza\nSana Iqbal",
  rowAmounts: "Rs. 46,500.00\nRs. 40,000.00\nRs. 36,200.00",
  totals: "Total Rs. 122,700.00", signature: "Finance officer",
});

// Result, unit and range columns; tests on a 5 mm pitch so rows line up.
const ROW_LH = 5 / (9 * 0.3528);
const column = (name, x, width, extra = {}) =>
  text(name, x, TOP + 41, width, 140, SIZE.table, REGULAR, { lineHeight: ROW_LH, ...extra });
export const externalLabA4 = a4([
  title("reportLabel"),
  rightValue("reportDate", TOP + 1, 80, strong),
  value("patientName", LEFT, TOP + 14, 110, 5, strong),
  value("patientMeta", RIGHT - 70, TOP + 14, 70, 5, { ...right, fontColor: GRAY, fontSize: SIZE.small }),
  value("referredBy", LEFT, TOP + 20, WIDTH, 5, { fontColor: GRAY, fontSize: SIZE.small }),
  label("testHeader", LEFT + 1.5, TOP + 34, 80),
  label("resultHeader", 106, TOP + 34, 47.5, right),
  label("refHeader", 160, TOP + 34, 35),
  line("tableRule", LEFT, TOP + 39, WIDTH),
  column("tests", LEFT + 1.5, 88),
  column("results", 106, 47.5, right),
  column("refRanges", 160, 35, { fontColor: GRAY }),
  text("summary", LEFT + 1.5, 232, WIDTH - 3, 20, SIZE.body, REGULAR),
  ...signature("signature"),
], {
  reportLabel: "External lab", reportDate: "29-Nov-2026",
  patientName: "Ayesha Bint Karim", patientMeta: "Age 32 · MRN 0042",
  referredBy: "Referred by Dr Naveed Ahmed", testHeader: "TEST", resultHeader: "RESULT", refHeader: "REFERENCE",
  tests: "Thyroid profile\nT3\nT4\nTSH", results: "\n1.2 ng/mL\n9.8 µg/dL\n3.1 mIU/L",
  refRanges: "\n0.8 - 2.0\n5.0 - 12.0\n0.4 - 4.0", summary: "Within normal limits.",
  signature: "Lab consultant",
});
