import type { ReportCanvas } from "./canvas";
import { EXPECTED_NEGATIVE, type LabReportTest } from "./data";
import { testFlag, trendPoints } from "./group";
import { drawNote, fitNote, NOTE_LINE } from "./notes";
import { labTrendSvg } from "./trendSvg";

const FLAG_COLORS = { low: "#1E40AF", high: "#B91C1C", normal: "#6B7280" };

export interface Row {
  test: LabReportTest;
  /** Whole row, notes included. */
  height: number;
  /** The table cells alone. */
  cells: number;
  notes: string[];
  result: string;
  /** Long text results take over the unit and reference columns. */
  wide: boolean;
}

/** Line breaks become "; " so a long text result cannot outgrow a page. */
function oneParagraph(value: string): string {
  return value.trim().replace(/([.,;:])?\s*\n\s*/g,(_, mark?: string) => (mark ? `${mark} ` : "; "));
}

function wideResultWidth(canvas: ReportCanvas): number {
  return canvas.style("cellFlag").position.x - canvas.style("cellResult").position.x;
}

/** One 5 mm line per row; more only for notes or text that would be cut off. */
export async function measureRow(canvas: ReportCanvas, test: LabReportTest): Promise<Row> {
  const line = canvas.style("cellTest").height;
  let result = oneParagraph(String(test.result ?? "")) || "—";
  const heights = [
    await canvas.textHeight("cellTest", test.calculated ? `${test.name} (calc)` : test.name),
  ];
  let resultHeight = await canvas.textHeight("cellResult", result);
  const wide = resultHeight > line * 2;
  if (wide) {
    const range = [test.reference, test.unit].filter(Boolean).join(" ");
    if (test.reference === EXPECTED_NEGATIVE) result += `\n${EXPECTED_NEGATIVE}`;
    else if (range) result += `\n${test.reference ? "Reference" : "Unit"}: ${range}`;
    resultHeight = await canvas.textHeight("cellResult", result, wideResultWidth(canvas));
  } else {
    heights.push(await canvas.textHeight("cellUnit", test.unit ?? ""));
    heights.push(await canvas.textHeight("cellRef", test.reference ?? ""));
  }
  const tallest = Math.max(resultHeight, ...heights);
  const cells = line * Math.max(1, Math.ceil(tallest / line - 0.05));
  // The trend line comes first, then the lab's own remark.
  const notes = [...(await fitNote(canvas, test.trend)), ...(await fitNote(canvas, test.note))];
  return { test, result, wide, cells, notes, height: cells + notes.length * NOTE_LINE };
}

async function drawName(canvas: ReportCanvas, { test, cells }: Row): Promise<void> {
  const at = { y: canvas.y, height: cells };
  const cell = canvas.style("cellTest");
  const used = test.calculated ? await canvas.textWidth("cellTest", test.name) : 0;
  const separate =
    test.calculated && canvas.has("cellCalc") && used + canvas.style("cellCalc").width <= cell.width;
  canvas.draw("cellTest", test.calculated && !separate ? `${test.name} (calc)` : test.name, at);
  if (separate) canvas.draw("cellCalc", "(calc)", { ...at, x: cell.position.x + used + 1 });
}

export async function drawRow(canvas: ReportCanvas, row: Row, date: string): Promise<void> {
  const { test, height, cells, wide } = row;
  const at = { y: canvas.y, height: cells };
  await drawName(canvas, row);
  canvas.draw("cellResult", row.result, wide ? { ...at, width: wideResultWidth(canvas) } : at);
  if (!wide) {
    canvas.draw("cellUnit", test.unit ?? "", at);
    canvas.draw("cellRef", test.reference ?? "", at);
  }
  const flag = testFlag(test);
  if (flag) canvas.draw("cellFlag", flag.toUpperCase(), { ...at, fontColor: FLAG_COLORS[flag] });

  const points = trendPoints(test, date);
  if (points && canvas.has("cellTrend")) {
    const { refMin, refMax } = test;
    const chart = canvas.style("cellTrend");
    const { width } = chart;
    const svg = labTrendSvg({ points, refMin, refMax, width, height: chart.height, compact: true });
    canvas.draw("cellTrend", svg, { y: canvas.y + (cells - chart.height) / 2 });
  }
  drawNote(canvas, row.notes, canvas.y + cells);
  canvas.y += height;
}
