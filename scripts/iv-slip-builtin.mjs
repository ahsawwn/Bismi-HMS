// The iv_order_80mm template: the slip a patient carries from the doctor to the
// pharmacy. Not on letterhead, no prices. Fields are filled by
// src/features/iv/lib/ivSlipInput.ts; keep the names in step with it.
const REGULAR = "SourceSans";
const SEMIBOLD = "SourceSansSemibold";
const ITALIC = "SourceSansItalic";
const INK = "#111827";
const GRAY = "#6B7280";
const X = 6; // 6 mm sides keep text inside the printable strip (docs/pdf-design-system.md)
const W = 68;
const DASHES = "- ".repeat(52).trim();

const text = (name, y, height, fontSize, fontName, extra = {}) => ({
  name, type: "text", position: { x: X, y }, width: W, height, fontSize, fontName,
  alignment: "left", verticalAlignment: "top", lineHeight: 1.15, characterSpacing: 0,
  fontColor: INK, content: "", ...extra,
});
const fixed = (name, y, height, fontSize, fontName, content, extra = {}) =>
  text(name, y, height, fontSize, fontName, { content, readOnly: true, ...extra });
const dashed = (name, y) =>
  fixed(name, y, 3, 7, REGULAR, DASHES, { fontColor: "#9CA3AF", alignment: "center" });
const center = { alignment: "center" };

export const ivSlipTemplate = {
  basePdf: { width: 80, height: 100, padding: [3, 6, 3, 6] },
  schemas: [[
    text("hospitalName", 3, 4, 8, REGULAR, { ...center, fontColor: GRAY }),
    fixed("title", 7.5, 5, 10, SEMIBOLD, "IV MEDICATION SLIP", center),
    dashed("divider1", 13),
    text("meta", 16.5, 4, 8, REGULAR),
    text("patient", 20.5, 5, 9, REGULAR, { dynamicFontSize: { min: 7, max: 9, fit: "horizontal" } }),
    text("doctor", 25.5, 4, 8, REGULAR, { fontColor: GRAY }),
    dashed("divider2", 30),
    fixed("ivLabel", 33.5, 4, 8, SEMIBOLD, "PRESCRIBED IV:", { characterSpacing: 0.3 }),
    text("ivItems", 38, 38, 8.5, REGULAR, { dynamicFontSize: { min: 6, max: 8.5, fit: "vertical" } }),
    dashed("divider3", 77),
    fixed("present", 80.5, 4, 7.5, ITALIC, "Present this slip at pharmacy to collect medication", center),
    text("verification", 84.5, 4, 7.5, SEMIBOLD, center),
    dashed("divider4", 89),
  ]],
  sampledata: [{
    hospitalName: "Bismi Complex Hospital",
    meta: "Token A-012 · 02-Dec-2026 · 10:30",
    patient: "Muhammad Abdullah · 12345-1234567-1",
    doctor: "Doctor: Dr. Ahmed Khan",
    ivItems: [
      "Fluid: Normal saline 0.9% (NS) 500 ml",
      "Rate: 100 ml/hr · Duration: 4 hr",
      "    + KCl 10 mEq",
      "    + Vitamin C 500 mg",
      "",
      "Fluid: Ringer lactate (RL) 1000 ml",
      "Rate: 125 ml/hr · Duration: 8 hr",
    ].join("\n"),
    verification: "Verification code: K7M2QX",
  }],
};
