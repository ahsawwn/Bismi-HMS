import type { Font, Template } from "@pdfme/common";

import { ReportCanvas } from "./canvas";
import { CATEGORY_GAP, drawBand, drawCategory } from "./category";
import { parseLabReport, reportFields, type LabReportData } from "./data";
import { groupTests, trendPoints } from "./group";
import { deltaCodes, drawAtAGlance, drawDeltaLegend, drawInterpretations } from "./summary";
import { drawPriorDates, withoutTrendColumn } from "./trend";
import { labTrendSvg } from "./trendSvg";

/** Style samples: repeated per category/test, or placed on the last page. */
const SAMPLES = new Set([
  "categoryBand", "categoryTitle", "profileName", "profileSuffix", "headRule",
  "headTest", "headResult", "headUnit", "headRef", "headFlag", "headRange", "headTrend",
  "cellTest", "cellResult", "cellUnit", "cellRef", "cellFlag", "cellTrend", "cellCalc", "cellNote",
  "deltaMarker", "rangeBar", "trendChart", "trendLabel", "interpretationSection", "continuedLabel",
  "atAGlanceBanner", "atAGlanceText",
  "signatureLine", "signatureName", "signatureTitle", "signaturePmdc",
  "labQrCode", "accreditationLine", "footerExtra",
]);
/** Room to sign above the signature line. */
const SIGNING_SPACE = 7;

/** Page 1: patient block plus anything an admin added in the designer. */
function drawFirstPage(
  canvas: ReportCanvas,
  template: Template,
  data: LabReportData,
  raw: Record<string, unknown>,
): void {
  const fields = reportFields(data);
  for (const schema of template.schemas.flat()) {
    if (SAMPLES.has(schema.name)) continue;
    const given = fields[schema.name] ?? (schema.readOnly ? undefined : raw[schema.name]);
    canvas.draw(schema.name, String(given ?? schema.content ?? ""));
  }
  drawAtAGlance(canvas, data);
  if (!data.show_hospital_header) return;
  canvas.draw("categoryTitle", data.hospital_name, { x: 15, y: 15, width: 180 });
  canvas.draw("cellUnit", data.hospital_address, { x: 15, y: 21, width: 180 });
}

function drawTrends(canvas: ReportCanvas, data: LabReportData): void {
  const charts = data.tests.flatMap((test) => {
    const points = trendPoints(test, data.visit_date);
    return points ? [{ test, points }] : [];
  });
  if (charts.length === 0 || !canvas.has("trendChart")) return;
  const { position, width, height } = canvas.style("trendChart");
  const rowHeight = height + (canvas.has("trendLabel") ? canvas.style("trendLabel").height : 0);
  if (!canvas.atPageTop) canvas.y += CATEGORY_GAP;
  if (!canvas.fits(canvas.style("categoryBand").height + rowHeight)) canvas.newPage();
  drawBand(canvas, "Trends");
  charts.forEach(({ test, points }, index) => {
    const second = index % 2 === 1;
    if (!second && !canvas.fits(rowHeight)) {
      canvas.newPage();
      drawBand(canvas, "Trends", true);
    }
    const x = position.x + (second ? width : 0);
    const { refMin, refMax } = test;
    canvas.draw("trendChart", labTrendSvg({ points, refMin, refMax, width, height }), { x, y: canvas.y });
    const range = [test.reference || "—", test.unit].filter(Boolean).join(" ");
    const caption = `${test.name} — Reference: ${range}`;
    canvas.draw("trendLabel", caption, { x, y: canvas.y + height });
    if (second || index === charts.length - 1) canvas.y += rowHeight;
  });
}

/** The whole block floats up to just below the content instead of always sitting
 * at its template position — a short page after an overflow signs right under its
 * own content rather than leaving a near-empty page above a bottom-pinned block. */
function drawSignature(canvas: ReportCanvas, data: LabReportData): void {
  if (canvas.y > canvas.signatureTop - SIGNING_SPACE) canvas.newPage();
  const top = Math.min(canvas.signatureTop, canvas.y + SIGNING_SPACE);
  const delta = top - canvas.signatureTop;
  const { signatureName, signaturePmdc } = reportFields(data);
  canvas.draw("signatureLine", "", { y: canvas.style("signatureLine").position.y + delta });
  if (signatureName) canvas.draw("signatureName", signatureName, { y: canvas.style("signatureName").position.y + delta });
  // Without a name, the lines below it move up into its place.
  const raised = !signatureName && canvas.has("signatureName") && canvas.has("signatureTitle");
  const lift = raised
    ? canvas.style("signatureTitle").position.y - canvas.style("signatureName").position.y
    : 0;
  const below = (name: string, value: string) => {
    if (value && canvas.has(name)) canvas.draw(name, value, { y: canvas.style(name).position.y - lift + delta });
  };
  below("signatureTitle", canvas.has("signatureTitle") ? String(canvas.style("signatureTitle").content ?? "") : "");
  below("signaturePmdc", signaturePmdc);
  drawFooter(canvas, data, delta);
}

/** Verification QR, accreditation and extra footer text, left of the signature; each optional. */
function drawFooter(canvas: ReportCanvas, data: LabReportData, delta: number): void {
  const { labQrCode, accreditationLine, footerExtra } = reportFields(data);
  const qr = Boolean(labQrCode && canvas.has("labQrCode"));
  if (qr) canvas.draw("labQrCode", labQrCode, { y: canvas.style("labQrCode").position.y + delta });
  // Without a QR the text moves left into its place.
  const shift = (name: string) => {
    const base = { y: canvas.style(name).position.y + delta };
    if (qr || !canvas.has("labQrCode")) return base;
    const { position, width } = canvas.style(name);
    const left = canvas.style("labQrCode").position.x;
    return { ...base, x: left, width: width + position.x - left };
  };
  if (accreditationLine) canvas.draw("accreditationLine", accreditationLine, shift("accreditationLine"));
  if (footerExtra) canvas.draw("footerExtra", footerExtra, shift("footerExtra"));
}

/** Turns the designer template plus report data into finished, fixed pages. */
export async function expandLabReport(
  template: Template,
  raw: Record<string, unknown>,
  font: Font,
): Promise<{ template: Template; input: Record<string, string> }> {
  const data = parseLabReport(raw);
  const layout = data.show_trend ? template : withoutTrendColumn(template);
  const canvas = new ReportCanvas(layout, font);
  drawFirstPage(canvas, layout, data, raw);
  const context = { date: data.visit_date, deltaCodes: deltaCodes(data) };
  for (const category of groupTests(data.tests)) {
    await drawCategory(canvas, category, context);
  }
  drawDeltaLegend(canvas, data);
  drawPriorDates(canvas, data.prior_dates_note);
  drawTrends(canvas, data);
  await drawInterpretations(canvas, data);
  drawSignature(canvas, data);
  return { template: { ...layout, schemas: canvas.pages }, input: canvas.input };
}
