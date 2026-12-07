// The patient_statement_a4 template. Patient fields, the period and the summary
// box print where they sit; everything else is a style sample that
// src/shared/lib/statement lays out per visit, charge and payment row.
// `showHospitalHeader` is the header toggle: set its content to "true" in the
// designer to print the hospital name (off by default, for letterhead paper).
import { BOLD, GRAY, HAIRLINE, INK, ITALIC, REGULAR, RULE, SEMIBOLD, STRIPE } from "./pdf-style.mjs";

const LEFT = 15;
/** Everything below the letterhead reserve moves with this (page 1 starts at 55 mm). */
const DY = 24;
const WIDTH = 180;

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
const gray = { fontColor: GRAY };
const right = { alignment: "right" };
const caps = { ...gray, characterSpacing: 0.3 };

const label = (name, x, y, content) => fixed(name, x, y, 20, 4.5, 8, SEMIBOLD, content, gray);
const value = (name, x, y, content) => text(name, x, y, 70, 4.5, 9.5, REGULAR, content, {
  dynamicFontSize: { min: 6, max: 9.5, fit: "horizontal" },
});

/** Columns as [key, width, title, alignment], laid side by side over the 180 mm body. */
function columnsOf(prefix, list, headY, cellY, samples) {
  let x = LEFT;
  const schemas = [];
  for (const [key, width, title, align] of list) {
    const extra = align === "right" ? right : {};
    schemas.push(fixed(`${prefix}Head${key}`, x + 1, headY, width - 2, 4.5, 8, SEMIBOLD, title.toUpperCase(), { ...caps, ...extra }));
    const [size, font, content, style] = samples[key];
    schemas.push(fixed(`${prefix}Cell${key}`, x + 1, cellY, width - 2, 4.5, size, font, content, { ...style, ...extra }));
    x += width;
  }
  return schemas;
}

const CHARGE_HEAD_Y = 100 + DY;
const VISIT_Y = 106 + DY;
const CHARGE_Y = 113 + DY;
const chargeColumns = columnsOf("charge", [
  ["Description", 105, "Description"], ["Amount", 25, "Amount", "right"],
  ["Paid", 25, "Paid", "right"], ["Balance", 25, "Balance", "right"],
], CHARGE_HEAD_Y, CHARGE_Y + 1.2, {
  Description: [9, REGULAR, "Consultation", {}], Amount: [9, REGULAR, "Rs. 500.00", {}],
  Paid: [9, REGULAR, "Rs. 0.00", {}], Balance: [9, SEMIBOLD, "Rs. 500.00", {}],
});

const PAY_HEAD_Y = 150 + DY;
const PAY_Y = 156 + DY;
const paymentColumns = columnsOf("pay", [
  ["Date", 25, "Date"], ["Method", 30, "Method"], ["Charge", 60, "Charge"],
  ["Reference", 40, "Reference"], ["Amount", 25, "Amount", "right"],
], PAY_HEAD_Y, PAY_Y + 1.2, {
  Date: [9, REGULAR, "02-Dec-2026", {}], Method: [9, REGULAR, "Card", {}],
  Charge: [9, REGULAR, "CBC profile", {}], Reference: [9, REGULAR, "APPR-221", gray],
  Amount: [9, REGULAR, "Rs. 300.00", {}],
});

const SUMMARY_Y = 62 + DY;
const summary = [
  ["Billed", LEFT, "Total billed", "Rs. 1,500.00"],
  ["Paid", LEFT + 60, "Total paid", "Rs. 500.00"],
  ["Outstanding", LEFT + 120, "Outstanding", "Rs. 1,000.00"],
].flatMap(([key, x, title, sample]) => [
  fixed(`summary${key}Label`, x, SUMMARY_Y + 3, 52, 4, 8, SEMIBOLD, title.toUpperCase(), caps),
  text(`summary${key}`, x, SUMMARY_Y + 8, 52, 5, 9.5, REGULAR, sample),
]);

const schemas = [
  fixed("showHospitalHeader", LEFT, 5, 60, 4, 6, REGULAR, "false", gray),
  fixed("headerName", LEFT, 15, WIDTH, 7, 14, SEMIBOLD, "Bismi Complex Hospital"),
  fixed("headerTagline", LEFT, 22.5, WIDTH, 4, 8, REGULAR, "Patient statement", gray),
  line("headerRule", LEFT, 28.5, WIDTH),

  fixed("statementTitle", LEFT, 31 + DY, 90, 7, 16, BOLD, "Patient statement"),
  text("statementMeta", 95, 31 + DY, 100, 9, 8, REGULAR, "Period: 01-Sep-2026 to 30-Nov-2026\nPatient #1042", { ...gray, ...right }),
  label("patientNameLabel", LEFT, 42 + DY, "Name"),
  value("patientName", 36, 42 + DY, "Muhammad Abdullah"),
  label("patientCnicLabel", LEFT, 47 + DY, "CNIC"),
  value("patientCnic", 36, 47 + DY, "12345-1234567-1"),
  label("patientPhoneLabel", 110, 42 + DY, "Phone"),
  value("patientPhone", 131, 42 + DY, "0300-1234567"),
  ...summary,

  // Samples, laid out one under another from `sectionLabel`'s y.
  fixed("sectionLabel", LEFT, 88 + DY, WIDTH, 6, 11, SEMIBOLD, "CHARGES", { characterSpacing: 0.3 }),
  ...chargeColumns,
  line("chargeHeadRule", LEFT, CHARGE_HEAD_Y + 5, WIDTH, RULE),
  // Visit rows read apart by weight, not by a band of colour.
  box("visitBand", LEFT, VISIT_Y, WIDTH, 6.5, {}),
  fixed("visitText", LEFT + 1, VISIT_Y + 1, 130, 4.5, 9, SEMIBOLD, "INV-20261202-004 · 02-Dec-2026 · Dr. Ahmed Khan"),
  fixed("visitBalance", LEFT + 130, VISIT_Y + 1, 49, 4.5, 9, SEMIBOLD, "Due Rs. 500.00", right),
  box("rowBand", LEFT, CHARGE_Y, WIDTH, 6.5, { color: STRIPE }),
  fixed("emptyText", LEFT + 1, 125 + DY, WIDTH - 2, 5, 9.5, ITALIC, "No charges in this period.", gray),
  ...paymentColumns,
  line("payHeadRule", LEFT, PAY_HEAD_Y + 5, WIDTH, RULE),
  fixed("reversalNote", LEFT + 1, PAY_Y + 6, 120, 3.5, 7.5, ITALIC, "Reversal of an earlier payment", gray),

  fixed("netLabel", LEFT + 1, 182 + DY, 110, 5, 9.5, SEMIBOLD, "Net balance due"),
  fixed("netValue", 125, 182 + DY, 69, 5, 9.5, SEMIBOLD, "Rs. 1,000.00", right),
  fixed("continuedLabel", LEFT, 15, 120, 4, 8, REGULAR, "Continued from page 1", gray),
  fixed("pageFooter", LEFT, 286, WIDTH, 4, 8, REGULAR, "Page 1 of 1", { ...gray, alignment: "center" }),
];

const charge = (description, amountPaise, paidPaise) =>
  ({ description, amountPaise, paidPaise, balancePaise: amountPaise - paidPaise });
const visit = (visitId, label, businessDate, doctorName, charges) => ({
  visitId, label, businessDate, doctorName, charges,
  amountPaise: charges.reduce((sum, c) => sum + c.amountPaise, 0),
  paidPaise: charges.reduce((sum, c) => sum + c.paidPaise, 0),
  balancePaise: charges.reduce((sum, c) => sum + c.balancePaise, 0),
});

export const statementSample = {
  hospitalName: "Bismi Complex Hospital", patientId: 1042, patientName: "Muhammad Abdullah",
  cnic: "12345-1234567-1", phone: "0300-1234567", fromDate: "2026-09-01", toDate: "2026-11-30",
  totalBilledPaise: 150000, totalPaidPaise: 50000, outstandingPaise: 100000,
  visits: [
    visit(2201, "Visit #2201", "2026-10-04", "Dr. Ahmed Khan", [charge("Consultation", 50000, 0)]),
    visit(2290, "INV-20261102-007", "2026-11-02", "Dr. Sana Iqbal",
      [charge("Consultation", 50000, 30000), charge("CBC profile", 30000, 0)]),
    visit(2344, "INV-20261121-003", "2026-11-21", null, [charge("Dressing", 20000, 20000)]),
  ],
  payments: [
    { businessDate: "2026-11-02", method: "Cash", chargeDescription: "Consultation", reference: null, amountPaise: 30000, reversal: false },
    { businessDate: "2026-11-21", method: "Card", chargeDescription: "Dressing", reference: "APPR-221", amountPaise: 20000, reversal: false },
  ],
};

export const statementTemplate = {
  basePdf: { width: 210, height: 297, padding: [15, 15, 15, 15] },
  schemas: [schemas],
  // Designer preview data, in the shape get_patient_statement_data returns.
  // pdfme inputs are text, so the lists travel as JSON.
  sampledata: [{
    ...statementSample,
    visits: JSON.stringify(statementSample.visits),
    payments: JSON.stringify(statementSample.payments),
  }],
};
