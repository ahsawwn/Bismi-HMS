import type { ReportCanvas } from "./canvas";

/** Height of one note line, in millimetres. */
export const NOTE_LINE = 3;
const MAX_LINES = 2;
const MAX_CHARS = 80;
/** From the left edge of the test column. */
const INDENT = 3;
const STYLE = { fontSize: 8, fontColor: "#6B7280", alignment: "left", verticalAlignment: "middle" };

const cut = (line: string, length: number) => `${line.slice(0, length).trimEnd()}…`;

/** At most two lines; "…" marks anything left out. Blank notes give no lines. */
export function noteLines(note: string | null | undefined): string[] {
  const lines = (note ?? "").split(/\r?\n/).map((line) => line.trim()).filter(Boolean);
  const shown = lines
    .slice(0, MAX_LINES)
    .map((line) => (line.length > MAX_CHARS ? cut(line, MAX_CHARS) : line));
  const last = shown.length - 1;
  if (lines.length > MAX_LINES && !shown[last].endsWith("…")) shown[last] += "…";
  return shown;
}

/** Templates saved before notes existed have no `cellNote`; the note still prints. */
function box(canvas: ReportCanvas) {
  if (canvas.has("cellNote")) {
    const { position, width } = canvas.style("cellNote");
    return { name: "cellNote", x: position.x, width, style: {} };
  }
  const name = canvas.has("cellCalc") ? "cellCalc" : "cellUnit";
  const x = canvas.style("cellTest").position.x + INDENT;
  const flag = canvas.style("cellFlag");
  return { name, x, width: flag.position.x + flag.width - x, style: STYLE };
}

/** Shortens lines of wide letters that would wrap at the note's own width. */
export async function fitNote(
  canvas: ReportCanvas,
  note: string | null | undefined,
): Promise<string[]> {
  const { name, width } = box(canvas);
  const fitted: string[] = [];
  for (const full of noteLines(note)) {
    let line = full;
    const oneLine = await canvas.textHeight(name, "x", width);
    while (line.length > 10 && (await canvas.textHeight(name, line, width)) > oneLine + 0.1) {
      line = cut(line, line.length - 5);
    }
    fitted.push(line);
  }
  return fitted;
}

export function drawNote(canvas: ReportCanvas, lines: string[], top: number): void {
  const { name, x, width, style } = box(canvas);
  lines.forEach((line, index) => {
    canvas.draw(name, line, { ...style, x, y: top + index * NOTE_LINE, width, height: NOTE_LINE });
  });
}
