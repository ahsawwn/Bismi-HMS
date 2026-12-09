// The walkin_lab_receipt_80mm template: the slip a walk-in lab patient keeps
// to collect results. Not on letterhead. Fields are filled by
// src/features/walkin-lab/lib/walkinReceiptInput.ts; the Rust builder
// (services/walkin_lab_service/receipt_print.rs) prints the same wording.
// pdfme pages have a fixed height, so up to ~12 test lines fit; the Rust
// engine (the default) grows the page with the test count instead.
const REGULAR = "SourceSans";
const SEMIBOLD = "SourceSansSemibold";
const INK = "#111827";
const GRAY = "#6B7280";
const X = 6; // 6 mm sides keep text inside the printable strip
const W = 68;
const DASHES = "- ".repeat(52).trim();

const text = (name, y, height, fontSize, fontName, extra = {}) => ({
  name, type: "text", position: { x: X, y }, width: W, height, fontSize, fontName,
  alignment: "left", verticalAlignment: "top", lineHeight: 1.2, characterSpacing: 0,
  fontColor: INK, content: "", ...extra,
});
const half = (name, y, height, fontSize, fontName, right, extra = {}) =>
  text(name, y, height, fontSize, fontName, {
    width: W / 2, position: { x: right ? X + W / 2 : X, y },
    alignment: right ? "right" : "left", ...extra,
  });
const fixed = (name, y, height, fontSize, fontName, content, extra = {}) =>
  text(name, y, height, fontSize, fontName, { content, readOnly: true, ...extra });
const dashed = (name, y) =>
  fixed(name, y, 3, 7, REGULAR, DASHES, { fontColor: "#9CA3AF", alignment: "center" });
const center = { alignment: "center" };

export const walkinLabReceiptTemplate = {
  basePdf: { width: 80, height: 140, padding: [3, 6, 3, 6] },
  schemas: [[
    text("hospitalName", 3, 4, 8, REGULAR, { ...center, fontColor: GRAY }),
    text("hospitalPhone", 7, 3.5, 7, REGULAR, { ...center, fontColor: GRAY }),
    dashed("divider1", 10.5),
    fixed("title", 13.5, 5, 10, SEMIBOLD, "LAB WALK-IN RECEIPT", center),
    text("meta", 18.5, 4, 8, REGULAR, center),
    dashed("divider2", 22.5),
    text("patient", 25.5, 13, 8, REGULAR, { dynamicFontSize: { min: 6.5, max: 8, fit: "horizontal" } }),
    dashed("divider3", 38.5),
    fixed("testsLabel", 41.5, 4, 7.5, SEMIBOLD, "TESTS ORDERED", { characterSpacing: 0.3 }),
    half("testNames", 45.5, 36, 8, REGULAR, false, { dynamicFontSize: { min: 6, max: 8, fit: "vertical" } }),
    half("testPrices", 45.5, 36, 8, REGULAR, true, { dynamicFontSize: { min: 6, max: 8, fit: "vertical" } }),
    dashed("divider4", 82),
    half("totalsLabels", 85, 17, 8.5, SEMIBOLD, false),
    half("totalsValues", 85, 17, 8.5, SEMIBOLD, true),
    text("balanceNote", 102, 3.5, 7, SEMIBOLD, center),
    dashed("divider5", 106),
    fixed("readyLabel", 109, 4.5, 9, SEMIBOLD, "*** RESULTS READY ***", center),
    text("reportingTime", 113.5, 6, 11, SEMIBOLD, center),
    dashed("divider6", 120),
    fixed("footer", 123, 7.5, 7, REGULAR,
      "Sample collected at Lab Counter\nKeep this receipt to collect results", center),
    dashed("divider7", 131),
  ]],
  sampledata: [{
    hospitalName: "Bismi Complex Hospital",
    hospitalPhone: "0300-0000000",
    meta: "Date: 09-Dec-2026    Time: 14:22",
    patient: "Patient: Muhammad Abdullah\nCNIC: 42101-1234567-1\nPhone: 0300-1234567",
    testNames: "CBC Profile\nFBS\nHbA1c",
    testPrices: "Rs 1,200.00\nRs 300.00\nRs 1,200.00",
    totalsLabels: "TOTAL\nPAID (Cash)",
    totalsValues: "Rs 2,700.00\nRs 2,700.00",
    balanceNote: "",
    reportingTime: "Today, 6:30 PM",
  }],
};
