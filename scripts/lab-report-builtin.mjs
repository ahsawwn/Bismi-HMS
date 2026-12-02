// The lab_report_a4 template. Patient block, signature block and page number sit
// where they print. Everything from `categoryBand` down is a read-only style
// sample: src/shared/lib/labReport repeats it per category, profile and test.
const REGULAR = "SourceSans";
const SEMIBOLD = "SourceSansSemibold";
const BOLD = "SourceSansBold";
const ITALIC = "SourceSansItalic";
const INK = "#000000";
const GRAY = "#6B7280";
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

const label = (name, x, y, content) => fixed(name, x, y, 23, 5, 9, SEMIBOLD, content);
const value = (name, x, y, content) => text(name, x, y, 58, 5, 9.5, REGULAR, content, {
  dynamicFontSize: { min: 5, max: 9.5, fit: "vertical" },
});
const gray = { fontColor: GRAY };

// The six columns fill the 180 mm body.
const columns = [["Test", 54], ["Result", 28], ["Unit", 18], ["Ref", 40], ["Flag", 20], ["Trend", 20]];
const titles = { Ref: "Reference" };
let x = LEFT;
const placed = columns.map(([key, width]) => {
  const column = { key, x, width };
  x += width;
  return column;
});
const headers = placed.map((column) =>
  fixed(`head${column.key}`, column.x, 87, column.width, 5, 8, SEMIBOLD, titles[column.key] ?? column.key, gray));
const cellStyle = {
  Test: [9.5, REGULAR, "Hemoglobin", {}],
  Result: [9.5, SEMIBOLD, "13.2", {}],
  Unit: [8.5, REGULAR, "g/dL", gray],
  Ref: [8.5, REGULAR, "13.0 - 17.0", gray],
  Flag: [8, BOLD, "NORMAL", gray],
};
const cells = placed
  .filter((column) => column.key !== "Trend")
  .map((column) => {
    const [size, font, content, extra] = cellStyle[column.key];
    return fixed(`cell${column.key}`, column.x, 92.5, column.width, 5, size, font, content, extra);
  });
const trendColumn = placed[placed.length - 1];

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

  { name: "categoryBand", type: "rectangle", position: { x: LEFT, y: 77 }, width: WIDTH, height: 6,
    color: "#F2F2F2", borderWidth: 0, borderColor: "", radius: 0, readOnly: true, content: "" },
  fixed("categoryTitle", 18, 77, 174, 6, 11, BOLD, "HEMATOLOGY", { characterSpacing: 0.3 }),
  fixed("profileName", LEFT, 83, 150, 5, 9.5, SEMIBOLD, "CBC"),
  fixed("profileSuffix", 24, 83, 30, 5, 8, ITALIC, "(Profile)", gray),
  ...headers,
  line("headRule", LEFT, 92, WIDTH),
  ...cells,
  fixed("cellCalc", 40, 92.5, 12, 5, 8, ITALIC, "(calc)", gray),
  fixed("cellNote", 18, 97.5, 157, 3, 8, ITALIC, "Fasting sample", gray),
  svg("cellTrend", trendColumn.x + 1, 92.5, 18, 5),
  svg("trendChart", LEFT, 110, 90, 40),
  fixed("trendLabel", LEFT, 150, 90, 5, 8, REGULAR, "Hemoglobin - Reference: 13.0 - 17.0 g/dL", gray),
  fixed("continuedLabel", LEFT, 15, 108, 4, 8, REGULAR, "Continued from page 1", gray),

  line("signatureLine", 135, 269, 60),
  text("signatureName", 115, 269.5, 80, 4.5, 9.5, SEMIBOLD, "Dr. Pathologist", { alignment: "right" }),
  fixed("signatureTitle", 115, 274, 80, 4, 8, REGULAR, "Pathologist", { alignment: "right", ...gray }),
  text("signaturePmdc", 115, 278, 80, 4, 8, REGULAR, "PMDC: -", { alignment: "right", ...gray }),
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
      history: [{ date: "2026-05-11", value: 251 }, { date: "2026-08-20", value: 238 }],
      trend: "Trend: 251 → 238 → 214",
    })),
];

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
    tests: JSON.stringify(tests),
  }],
};
