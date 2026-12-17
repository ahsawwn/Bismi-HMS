import type { ReportCanvas } from "./canvas";
import { CATEGORY_GAP, drawBand } from "./category";
import type { AtAGlance, LabReportData, LabReportInterpretation } from "./data";
import { drawNote, NOTE_LINE } from "./notes";
import { FLAG_COLORS } from "./trendSvg";

const AMBER = "#F59E0B";
/** Source Sans 3 has no "⚠", so the warning mark is a triangle it does have. */
export const WARNING_MARK = "▲";
const ROW_GAP = 1;
const LEGEND_GAP = 2;
const SEVERITY_COLORS = { urgent: FLAG_COLORS.high, warning: AMBER, note: FLAG_COLORS.normal };

const plural = (count: number, word: string) => `${count} ${word}${count === 1 ? "" : "s"}`;

/**
 * Banner wording and colour: red with a critical result, amber when something is confirmed
 * abnormal, gray for "all normal" or, when nothing is actually abnormal but not everything could
 * be judged (refused/pending/unparseable results), a neutral "N of M reviewed" — never a false
 * "all normal" claim.
 */
export function atAGlanceBanner(summary: AtAGlance): { text: string; color: string } {
  if (summary.criticalCount > 0) {
    const text = `${WARNING_MARK} ${plural(summary.criticalCount, "critical result")} — review immediately`;
    return { text, color: FLAG_COLORS.high };
  }
  if (summary.allNormal) return { text: "All results within reference range", color: FLAG_COLORS.normal };
  if (summary.abnormalCount > 0) {
    return { text: `${plural(summary.abnormalCount, "result")} outside reference range`, color: AMBER };
  }
  return { text: `${summary.reviewedCount} of ${summary.totalTests} results reviewed`, color: FLAG_COLORS.normal };
}

/** Page 1, between the patient block and the first results table. */
export function drawAtAGlance(canvas: ReportCanvas, data: LabReportData): void {
  if (!data.atAGlance || !canvas.has("atAGlanceText")) return;
  const { text, color } = atAGlanceBanner(data.atAGlance);
  canvas.draw("atAGlanceBanner", "", { borderColor: color });
  canvas.draw("atAGlanceText", text, { fontColor: color });
}

/** "▲ Urgent: Potassium (6.8): …", one plain line per reviewed interpretation. */
export function interpretationText(row: LabReportInterpretation): string {
  const prefix = row.severity === "urgent" ? `${WARNING_MARK} Urgent: ` : "";
  const result = row.result?.trim() ? ` (${row.result.trim()})` : "";
  const meaning = [row.shortMeaning.trim(), row.longMeaning?.trim()].filter(Boolean).join(" ");
  return `${prefix}${row.testName}${result}: ${meaning}`;
}

const TITLE = "What these results mean";

/** After the results and trends; nothing without a reviewed interpretation. */
export async function drawInterpretations(canvas: ReportCanvas, data: LabReportData): Promise<void> {
  if (data.interpretationRows.length === 0 || !canvas.has("interpretationSection")) return;
  const style = canvas.style("interpretationSection");
  const rows = await Promise.all(
    data.interpretationRows.map(async (row) => {
      const text = interpretationText(row);
      const height = Math.max(style.height, await canvas.textHeight("interpretationSection", text));
      return { text, height, color: SEVERITY_COLORS[row.severity] };
    }),
  );
  const band = canvas.style("categoryBand").height;
  if (!canvas.atPageTop) canvas.y += CATEGORY_GAP;
  if (!canvas.fits(band + ROW_GAP + rows[0].height)) canvas.newPage();
  drawBand(canvas, TITLE);
  canvas.y += ROW_GAP;
  for (const row of rows) {
    if (!canvas.fits(row.height)) {
      canvas.newPage();
      drawBand(canvas, TITLE, true);
      canvas.y += ROW_GAP;
    }
    canvas.draw("interpretationSection", row.text, { y: canvas.y, height: row.height, fontColor: row.color });
    canvas.y += row.height + ROW_GAP;
  }
}

/** Explains the Δ beside a result, only when one was printed. */
export function drawDeltaLegend(canvas: ReportCanvas, data: LabReportData): void {
  const marked = data.tests.some((test) => test.code && data.deltaFlags[test.code.trim()]?.significant);
  if (!marked || !canvas.has("deltaMarker")) return;
  const mark = String(canvas.style("deltaMarker").content || "Δ");
  if (!canvas.fits(LEGEND_GAP + NOTE_LINE)) canvas.newPage();
  else canvas.y += LEGEND_GAP;
  drawNote(canvas, [`${mark} Changed markedly since the previous result.`], canvas.y);
  canvas.y += NOTE_LINE;
}

/** Significant delta flags, by test code. */
export function deltaCodes(data: LabReportData): Set<string> {
  return new Set(
    Object.entries(data.deltaFlags).flatMap(([code, flag]) => (flag.significant ? [code.trim()] : [])),
  );
}
