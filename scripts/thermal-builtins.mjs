// 80 mm thermal pdfme templates: token slip and invoice receipt. Not on
// letterhead, so the hospital name prints once in 8 pt gray; no address, no
// footer band. 6 mm sides keep text inside the printable strip
// (docs/pdf-design-system.md). Field names are the ones features already send.
import { BOLD, GRAY, INK, REGULAR, SEMIBOLD, SIZE, THERMAL, TRACKING } from "./pdf-style.mjs";

const X = THERMAL.side;
const W = THERMAL.content;
const DASHES = "- ".repeat(52).trim();

const text = (name, y, height, fontSize, fontName, extra = {}) => ({
  name, type: "text", position: { x: X, y }, width: W, height, fontSize, fontName,
  alignment: "left", verticalAlignment: "top", lineHeight: 1.15, characterSpacing: 0,
  fontColor: INK, content: "", ...extra,
});
const fixed = (name, y, height, fontSize, fontName, content, extra = {}) =>
  text(name, y, height, fontSize, fontName, { content, readOnly: true, ...extra });
const dashed = (name, y) => fixed(name, y, 3, 7, REGULAR, DASHES, { fontColor: "#9CA3AF", alignment: "center" });
const label = (name, y) => text(name, y, 4, 7, SEMIBOLD, { fontColor: GRAY, characterSpacing: TRACKING });
const center = { alignment: "center" };
const right = { alignment: "right" };
const hospital = (y = 3) => text("hospitalName", y, 4, SIZE.small, REGULAR, { ...center, fontColor: GRAY });
const thermal = (height, schemas, sample) => ({
  basePdf: { width: THERMAL.width, height, padding: [3, X, 3, X] },
  schemas: [schemas],
  sampledata: [sample],
});

export const tokenThermal = thermal(110, [
  hospital(),
  label("tokenLabel", 9),
  dashed("divider", 13),
  // The token is read from across the waiting room: 48 pt.
  text("tokenNumber", 17, 20, 48, BOLD, { ...center, dynamicFontSize: { min: 28, max: 48, fit: "horizontal" } }),
  dashed("divider2", 39),
  label("patientLabel", 43),
  text("patientName", 47, 6, 10, SEMIBOLD, { dynamicFontSize: { min: 7, max: 10, fit: "horizontal" } }),
  label("doctorLabel", 55),
  text("doctorName", 59, 6, 10, SEMIBOLD),
  text("visitDate", 66, 5, SIZE.small, REGULAR, { fontColor: GRAY }),
  dashed("divider3", 73),
  text("footer", 77, 5, SIZE.small, REGULAR, center),
], {
  hospitalName: "Bismi Complex Hospital", tokenLabel: "TOKEN", tokenNumber: "A-042",
  patientLabel: "PATIENT", patientName: "A very long patient name for wrap testing",
  doctorLabel: "DOCTOR", doctorName: "Dr Ayesha Khan",
  visitDate: "29-Nov-2026 10:30", footer: "Please wait until called.",
});

const ROW_LH = 5 / (8 * 0.3528);
const column = (name, y, height, extra = {}) =>
  text(name, y, height, 8, REGULAR, { lineHeight: ROW_LH, ...extra });
export const invoiceThermal = thermal(170, [
  hospital(),
  label("invoiceLabel", 9),
  text("invoiceNumber", 9, 4, 8, SEMIBOLD, right),
  dashed("divider", 14),
  text("patientName", 18, 6, 10, SEMIBOLD),
  text("doctorName", 24, 5, 8, REGULAR, { fontColor: GRAY }),
  text("visitDate", 29, 5, 8, REGULAR, { fontColor: GRAY }),
  dashed("divider2", 35),
  label("itemsHeader", 39),
  { ...label("itemsAmountHeader", 39), alignment: "right" },
  column("items", 44, 50, { width: W - 26 }),
  { ...column("itemAmounts", 44, 50, right) },
  column("profileItems", 95, 20, { fontColor: GRAY, fontSize: 7 }),
  dashed("divider3", 117),
  column("paidLines", 121, 15, { width: W - 26 }),
  { ...column("paidAmounts", 121, 15, right) },
  text("totalLabel", 138, 5, 9, SEMIBOLD),
  text("total", 138, 5, 9, SEMIBOLD, right),
  text("due", 145, 7, 11, BOLD, center),
  text("footer", 155, 5, 7, REGULAR, { ...center, fontColor: GRAY }),
], {
  hospitalName: "Bismi Complex Hospital", invoiceLabel: "INVOICE", invoiceNumber: "INV-20261129-001",
  patientName: "Long patient name wrapped safely", doctorName: "Dr Ayesha Khan", visitDate: "29-Nov-2026",
  itemsHeader: "ITEM", itemsAmountHeader: "AMOUNT",
  items: "Consultation\nCBC (profile)", itemAmounts: "Rs. 500.00\nRs. 800.00",
  profileItems: "  HB\n  TLC\n  Platelets",
  paidLines: "Cash\nCard", paidAmounts: "Rs. 500.00\nRs. 300.00",
  totalLabel: "TOTAL", total: "Rs. 1,300.00", due: "BALANCE DUE Rs. 500.00", footer: "Thank you",
});
