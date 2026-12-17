import type { RxCanvas } from "./canvas";
import type { PrescriptionPrintItem } from "./data";

const COLUMNS = ["No", "Medicine", "Dosage", "Frequency", "Duration", "Notes"] as const;
/** Space above and below the text inside a row. */
const ROW_PADDING = 1.5;

/** The header row, repeated at the top of every page the table reaches. */
export function drawTableHeader(canvas: RxCanvas): void {
  const top = canvas.style("headNo").position.y;
  const rule = canvas.style("headRule").position.y;
  for (const column of COLUMNS) {
    const name = `head${column}`;
    canvas.draw(name, String(canvas.style(name).content ?? ""), {
      y: canvas.y + canvas.style(name).position.y - top,
    });
  }
  canvas.draw("headRule", "", { y: canvas.y + rule - top });
  canvas.y += rule - top + 1;
}

function cellValues(item: PrescriptionPrintItem, index: number): Record<(typeof COLUMNS)[number], string> {
  return {
    No: String(index + 1),
    Medicine: item.medicineName,
    Dosage: item.dosage ?? "—",
    Frequency: item.frequency ?? "—",
    Duration: item.duration ?? "—",
    Notes: item.notes ?? "",
  };
}

/** Purpose stacks below Medicine/generic; instructions stacks below Notes —
 * the same mechanism as `cellGeneric` under `cellMedicine`, never a second
 * table. Both are skipped on an older saved template that lacks them. */
async function rowHeight(canvas: RxCanvas, values: Record<string, string>, item: PrescriptionPrintItem) {
  const band = canvas.style("rowBand").height;
  let tallest = 0;
  for (const column of COLUMNS) {
    let height = await canvas.heightOf(`cell${column}`, values[column]);
    if (column === "Medicine") {
      if (item.genericName) height += await canvas.heightOf("cellGeneric", item.genericName);
      if (item.indication && canvas.has("cellPurpose")) {
        height += await canvas.heightOf("cellPurpose", `Use: ${item.indication}`);
      }
    }
    if (column === "Notes" && item.instructions && canvas.has("cellInstructions")) {
      height += await canvas.heightOf("cellInstructions", item.instructions);
    }
    tallest = Math.max(tallest, height);
  }
  return Math.max(band, tallest + 2 * ROW_PADDING);
}

async function drawRow(canvas: RxCanvas, item: PrescriptionPrintItem, index: number, height: number) {
  const values = cellValues(item, index);
  // Every second row gets the light band, so long lists stay easy to follow.
  if (index % 2 === 1) canvas.draw("rowBand", "", { y: canvas.y, height });
  for (const column of COLUMNS) {
    const name = `cell${column}`;
    const cellHeight = await canvas.heightOf(name, values[column]);
    canvas.draw(name, values[column], { y: canvas.y + ROW_PADDING, height: cellHeight });
  }
  let medicineBelow = await canvas.heightOf("cellMedicine", values.Medicine);
  if (item.genericName) {
    canvas.draw("cellGeneric", item.genericName, { y: canvas.y + ROW_PADDING + medicineBelow });
    medicineBelow += await canvas.heightOf("cellGeneric", item.genericName);
  }
  if (item.indication) {
    canvas.draw("cellPurpose", `Use: ${item.indication}`, { y: canvas.y + ROW_PADDING + medicineBelow });
  }
  if (item.instructions) {
    const notesBelow = await canvas.heightOf("cellNotes", values.Notes);
    canvas.draw("cellInstructions", item.instructions, { y: canvas.y + ROW_PADDING + notesBelow });
  }
  canvas.y += height;
}

/** Medicine rows; a row that does not fit starts a new page with the header again. */
export async function drawMedicines(canvas: RxCanvas, items: PrescriptionPrintItem[]): Promise<void> {
  drawTableHeader(canvas);
  if (items.length === 0) {
    canvas.draw("emptyMedicines", String(canvas.style("emptyMedicines").content ?? ""), {
      y: canvas.y + ROW_PADDING,
    });
    canvas.y += canvas.style("rowBand").height;
    return;
  }
  for (const [index, item] of items.entries()) {
    const height = await rowHeight(canvas, cellValues(item, index), item);
    if (!canvas.fits(height)) {
      canvas.newPage();
      drawTableHeader(canvas);
    }
    await drawRow(canvas, item, index, height);
  }
}
