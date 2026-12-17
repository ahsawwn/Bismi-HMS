import { deflateSync } from "node:zlib";

// The lab_report_a4 template. Patient block, signature block and page number sit
// where they print. Everything from `categoryBand` down is a read-only style
// sample: src/shared/lib/labReport repeats it per category, profile and test.
const REGULAR = "SourceSans";
const SEMIBOLD = "SourceSansSemibold";
const BOLD = "SourceSansBold";
const ITALIC = "SourceSansItalic";
const INK = "#000000";
const GRAY = "#6B7280";
const RED = "#B91C1C";
const AMBER = "#F59E0B";
const LEFT = 15;
const WIDTH = 180;

const text = (name, x, y, width, height, fontSize, fontName, content, extra = {}) => ({
  name, type: "text", position: { x, y }, width, height, fontSize, fontName, content,
  alignment: "left", verticalAlignment: "middle", lineHeight: 1, characterSpacing: 0,
  fontColor: INK, ...extra,
});
const fixed = (...args) => ({ ...text(...args), readOnly: true });
const line = (name, x, y, width) => ({
  name, type: "line", position: { x, y }, width, height: 0.176, color: GRAY, readOnly: true, content: "",
});
const svg = (name, x, y, width, height) => ({
  name, type: "svg", position: { x, y }, width, height, readOnly: true, content: "",
});
const image = (name, x, y, width, height) => ({
  name, type: "image", position: { x, y }, width, height, readOnly: true,
  // A 1x1 transparent PNG, so the element is a valid image even unopened in the designer.
  content: "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNk+A8AAQUBAScY42YAAAAASUVORK5CYII=",
});

const label = (name, x, y, content) => fixed(name, x, y, 23, 5, 9, SEMIBOLD, content);
const value = (name, x, y, content) => text(name, x, y, 58, 5, 9.5, REGULAR, content, {
  dynamicFontSize: { min: 5, max: 9.5, fit: "vertical" },
});
const gray = { fontColor: GRAY };

// The seven columns fill the 180 mm body.
const columns = [
  ["Test", 48], ["Result", 24], ["Unit", 16], ["Ref", 30], ["Flag", 16], ["Range", 26], ["Trend", 20],
];
const titles = { Ref: "Reference" };
// Results start under the at-a-glance banner; the row samples below are styles only.
const BODY = 82;
let x = LEFT;
const placed = columns.map(([key, width]) => {
  const column = { key, x, width };
  x += width;
  return column;
});
const headers = placed.map((column) =>
  fixed(`head${column.key}`, column.x, BODY + 10, column.width, 5, 8, SEMIBOLD, titles[column.key] ?? column.key, gray));
const cellStyle = {
  Test: [9.5, REGULAR, "Hemoglobin", {}],
  Result: [9.5, SEMIBOLD, "13.2", {}],
  Unit: [8.5, REGULAR, "g/dL", gray],
  Ref: [8.5, REGULAR, "13.0 - 17.0", gray],
  Flag: [8, BOLD, "NORMAL", gray],
};
const cells = placed
  .filter((column) => column.key !== "Trend" && column.key !== "Range")
  .map((column) => {
    const [size, font, content, extra] = cellStyle[column.key];
    return fixed(`cell${column.key}`, column.x, BODY + 15.5, column.width, 5, size, font, content, extra);
  });
const column = (key) => placed.find((entry) => entry.key === key);
const trendColumn = column("Trend");
const rangeColumn = column("Range");
const resultColumn = column("Result");

const schemas = [
  label("patientLabel", LEFT, 55, "Patient:"),
  value("patient", 38, 55, "Muhammad Abdullah"),
  label("ageGenderLabel", LEFT, 60, "Age / Gender:"),
  value("ageGender", 38, 60, "42 Y / Male"),
  label("cnicLabel", LEFT, 65, "CNIC:"),
  value("cnic", 38, 65, "12345-1234567-1"),
  label("dateLabel", 114, 55, "Date:"),
  value("date", 137, 55, "02-Dec-2026"),
  label("reportNoLabel", 114, 60, "Report #:"),
  value("reportNo", 137, 60, "LAB-1042"),
  label("referredByLabel", 114, 65, "Referred by:"),
  value("referredBy", 137, 65, "Dr. Ahmed Khan"),
  line("patientRule", LEFT, 72, WIDTH),
  // Always printed on page 1; its border and text colour follow the worst result.
  { name: "atAGlanceBanner", type: "rectangle", position: { x: LEFT, y: 74.5 }, width: WIDTH, height: 6,
    color: "#FFFFFF", borderWidth: 0.4, borderColor: RED, radius: 1, readOnly: true, content: "" },
  fixed("atAGlanceText", 18, 74.5, 174, 6, 9.5, BOLD, "▲ 1 critical result — review immediately", {
    fontColor: RED,
  }),

  { name: "categoryBand", type: "rectangle", position: { x: LEFT, y: BODY }, width: WIDTH, height: 6,
    color: "#F2F2F2", borderWidth: 0, borderColor: "", radius: 0, readOnly: true, content: "" },
  fixed("categoryTitle", 18, BODY, 174, 6, 11, BOLD, "HEMATOLOGY", { characterSpacing: 0.3 }),
  fixed("profileName", LEFT, BODY + 6, 150, 5, 9.5, SEMIBOLD, "CBC"),
  fixed("profileSuffix", 24, BODY + 6, 30, 5, 8, ITALIC, "(Profile)", gray),
  ...headers,
  line("headRule", LEFT, BODY + 15, WIDTH),
  ...cells,
  fixed("cellCalc", 40, BODY + 15.5, 12, 5, 8, ITALIC, "(calc)", gray),
  fixed("cellNote", 18, BODY + 20.5, 157, 3, 8, ITALIC, "Fasting sample", gray),
  // A significant change against the previous result, placed just after the value.
  fixed("deltaMarker", resultColumn.x + 10, BODY + 15.5, 4, 5, 8, BOLD, "Δ", { fontColor: AMBER }),
  svg("rangeBar", rangeColumn.x + 1, BODY + 16, rangeColumn.width - 2, 4),
  svg("cellTrend", trendColumn.x + 1, BODY + 15.5, 18, 5),
  svg("trendChart", LEFT, BODY + 33, 90, 40),
  fixed("trendLabel", LEFT, BODY + 73, 90, 5, 8, REGULAR, "Hemoglobin - Reference: 13.0 - 17.0 g/dL", gray),
  // One per reviewed interpretation; colour by severity (urgent red, warning amber, note gray).
  fixed("interpretationSection", 18, BODY + 80, 177, 4.5, 8.5, REGULAR,
    "Hemoglobin (11.8): Below the reference range.", { lineHeight: 1.15, verticalAlignment: "top", ...gray }),
  fixed("continuedLabel", LEFT, 15, 108, 4, 8, REGULAR, "Continued from page 1", gray),

  line("signatureLine", 135, 269, 60),
  text("signatureName", 115, 269.5, 80, 4.5, 9.5, SEMIBOLD, "Dr. Pathologist", { alignment: "right" }),
  fixed("signatureTitle", 115, 274, 80, 4, 8, REGULAR, "Pathologist", { alignment: "right", ...gray }),
  text("signaturePmdc", 115, 278, 80, 4, 8, REGULAR, "PMDC: -", { alignment: "right", ...gray }),
  // Last page, left of the signature; each prints only when it has a value.
  image("labQrCode", LEFT, 263, 18, 18),
  text("accreditationLine", 36, 266, 76, 4, 8, SEMIBOLD, "", gray),
  text("footerExtra", 36, 270.5, 76, 8, 7.5, REGULAR, "", {
    ...gray, lineHeight: 1.1, verticalAlignment: "top",
  }),
];

// [name, result, unit, refMin, refMax, calculated]
const panel = (category, profile, rows) => rows.map(([name, result, unit, refMin, refMax, calculated = false]) => ({
  name, category, profile, result, unit, reference: `${refMin} - ${refMax}`, refMin, refMax, calculated,
}));
const tests = [
  ...panel("Hematology", "CBC Profile", [
    ["Hemoglobin", "11.8", "g/dL", 13, 17], ["RBC Count", "4.62", "10^6/µL", 4.5, 5.9],
    ["Hematocrit", "36.1", "%", 40, 52], ["MCV", "78.1", "fL", 80, 100, true],
    ["MCH", "25.5", "pg", 27, 33, true], ["MCHC", "32.7", "g/dL", 32, 36, true],
    ["WBC Count", "12.4", "10^3/µL", 4, 11], ["Platelets", "268", "10^3/µL", 150, 400],
  ]),
  ...panel("Biochemistry", "LFT Profile", [
    ["Bilirubin Total", "0.8", "mg/dL", 0.2, 1.2], ["ALT (SGPT)", "62", "U/L", 7, 56],
    ["AST (SGOT)", "38", "U/L", 10, 40], ["Alkaline Phosphatase", "96", "U/L", 44, 147],
  ]),
  ...panel("Biochemistry", null, [["Fasting Blood Sugar", "104", "mg/dL", 70, 100]])
    .map((test) => ({ ...test, note: "Fasting sample" })),
  ...panel("Biochemistry", null, [["Cholesterol, Total", "214", "mg/dL", 125, 200]])
    .map((test) => ({
      ...test,
      code: "CHOL",
      method: "Enzymatic (CHOD-PAP)",
      history: [{ date: "2026-05-11", value: 251 }, { date: "2026-08-20", value: 238 }],
      trend: "Trend: 251 → 238 → 214",
    })),
  // Past its panic value: the range bar draws a critical marker.
  ...panel("Biochemistry", "Electrolytes", [["Potassium", "6.8", "mmol/L", 3.5, 5.1]])
    .map((test) => ({ ...test, code: "K", criticalLow: 2.5, criticalHigh: 6.5, method: "Ion-selective electrode" })),
  { name: "HBsAg", category: "Serology", result: "Negative", reference: "Expected: Negative" },
];
tests[0] = { ...tests[0], code: "HB", criticalLow: 7, criticalHigh: 20 };

/** The banner counts, as `atAGlanceOf` gives them for this sample. */
function atAGlance() {
  const outside = (test) => {
    const value = Number(test.result);
    return test.refMin != null && Number.isFinite(value) && (value < test.refMin || value > test.refMax);
  };
  const critical = (test) => Number(test.result) < test.criticalLow || Number(test.result) > test.criticalHigh;
  const abnormalCount = tests.filter((test) => outside(test) || critical(test)).length;
  return {
    totalTests: tests.length, abnormalCount, criticalCount: tests.filter(critical).length,
    // Every sample test has a real, parseable result, so all of them were reviewed.
    reviewedCount: tests.length,
    allNormal: abnormalCount === 0,
  };
}
/**
 * An opaque 21x21 checker standing in for the server's verification QR. A transparent 1x1 PNG
 * prints as a black square, so the sample needs a real, visible image.
 */
function placeholderQr() {
  const size = 21;
  const pixels = [];
  for (let y = 0; y < size; y += 1) {
    pixels.push(0);
    for (let x = 0; x < size; x += 1) pixels.push((x + y) % 2 ? 0 : 255);
  }
  const table = Array.from({ length: 256 }, (_, n) => {
    let c = n;
    for (let k = 0; k < 8; k += 1) c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1;
    return c >>> 0;
  });
  const crc = (bytes) => {
    let c = 0xffffffff;
    for (const byte of bytes) c = table[(c ^ byte) & 0xff] ^ (c >>> 8);
    return (c ^ 0xffffffff) >>> 0;
  };
  const chunk = (type, data) => {
    const body = Buffer.concat([Buffer.from(type), data]);
    const length = Buffer.alloc(4);
    length.writeUInt32BE(data.length);
    const check = Buffer.alloc(4);
    check.writeUInt32BE(crc(body));
    return Buffer.concat([length, body, check]);
  };
  const header = Buffer.alloc(13);
  header.writeUInt32BE(size, 0);
  header.writeUInt32BE(size, 4);
  header[8] = 8; // 8-bit grayscale, no alpha
  const png = Buffer.concat([
    Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]),
    chunk("IHDR", header), chunk("IDAT", deflateSync(Buffer.from(pixels))), chunk("IEND", Buffer.alloc(0)),
  ]);
  return `data:image/png;base64,${png.toString("base64")}`;
}

// Sample wording only, to show the layout; real rows come from reviewed interpretations.
const interpretationRows = [
  { testName: "Potassium", result: "6.8", shortMeaning: "Sample interpretation text (urgent).",
    longMeaning: null, severity: "urgent" },
  { testName: "Hemoglobin", result: "11.8", shortMeaning: "Sample interpretation text (warning).",
    longMeaning: "A second sentence of sample text shows how a longer meaning wraps.", severity: "warning" },
];
const deltaFlags = { CHOL: { percentChange: -10.1, significant: true }, HB: { percentChange: -2, significant: false } };

export const labReportTemplate = {
  basePdf: {
    width: 210,
    height: 297,
    padding: [15, 15, 15, 15],
    staticSchema: [
      fixed("pageNumber", LEFT, 286, WIDTH, 4, 8, REGULAR, "Page {currentPage} of {totalPages}", {
        alignment: "center", ...gray,
      }),
    ],
  },
  schemas: [schemas],
  // The sample test list is JSON text, like every other pdfme input.
  sampledata: [{
    patient_name: "Muhammad Abdullah", age: "42", gender: "Male", cnic: "12345-1234567-1",
    visit_date: "2026-12-02", lab_order_short_id: "LAB-1042", doctor_name: "Dr. Ahmed Khan",
    pathologist_name: "", pathologist_pmdc: "", show_hospital_header: "false",
    prior_dates_note: "Prior results shown from: 11-May-2026, 20-Aug-2026",
    accreditation_text: "Sample accreditation line",
    report_footer_extra: "Sample footer text: results relate only to the sample received.",
    qr_data_uri: placeholderQr(),
    tests: JSON.stringify(tests),
    atAGlance: JSON.stringify(atAGlance()),
    interpretationRows: JSON.stringify(interpretationRows),
    deltaFlags: JSON.stringify(deltaFlags),
  }],
};
