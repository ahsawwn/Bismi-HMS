import type { Template } from "@pdfme/common";

import type { ReportCanvas } from "./canvas";
import { reportDate } from "./data";
import { drawNote, NOTE_LINE } from "./notes";

/** Gap between the last results table and the prior-dates note. */
const NOTE_GAP = 2;

/**
 * Same wording as `trend_text` in `report_service/lab_table.rs`: two or more numeric priors run
 * into today's value; one prior, or a positive/negative test, prints as "Previous: …".
 */
export function trendText(numeric: boolean, priors: string[], current: string | null): string {
  const last = priors[priors.length - 1];
  if (priors.length === 0) return "";
  if (!numeric || priors.length === 1) return `Previous: ${last}`;
  const today = current?.trim();
  return [...priors, ...(today ? [today] : [])].join(" → ");
}

/** "Prior results shown from: 01-Sep-2025, 15-Nov-2025", or "" without priors. */
export function priorDatesNote(dates: string[]): string {
  const unique = [...new Set(dates)].sort();
  return unique.length ? `Prior results shown from: ${unique.map(reportDate).join(", ")}` : "";
}

/** Settings → Lab switched prior results off: no Trend column at all. */
export function withoutTrendColumn(template: Template): Template {
  const hidden = new Set(["headTrend", "cellTrend"]);
  return {
    ...template,
    schemas: template.schemas.map((page) => page.filter((schema) => !hidden.has(schema.name))),
  };
}

/** Under the last table, so nobody takes an earlier value for one of this order. */
export function drawPriorDates(canvas: ReportCanvas, note: string): void {
  if (!note) return;
  if (!canvas.fits(NOTE_GAP + NOTE_LINE)) canvas.newPage();
  else canvas.y += NOTE_GAP;
  drawNote(canvas, [note], canvas.y);
  canvas.y += NOTE_LINE;
}
