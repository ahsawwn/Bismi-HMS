import type { RxCanvas } from "../prescription/canvas";

/** Space above and below the text inside a row. */
export const ROW_PADDING = 1.2;

export const CHARGE_COLUMNS = ["Description", "Amount", "Paid", "Balance"] as const;
export const PAYMENT_COLUMNS = ["Date", "Method", "Charge", "Reference", "Amount"] as const;

/** A table's header row, repeated at the top of every page the table reaches. */
export function drawHeader(canvas: RxCanvas, prefix: string, columns: readonly string[]): void {
  const first = `${prefix}Head${columns[0]}`;
  const top = canvas.style(first).position.y;
  const rule = canvas.style(`${prefix}HeadRule`).position.y;
  for (const column of columns) {
    const name = `${prefix}Head${column}`;
    canvas.draw(name, String(canvas.style(name).content ?? ""), {
      y: canvas.y + canvas.style(name).position.y - top,
    });
  }
  canvas.draw(`${prefix}HeadRule`, "", { y: canvas.y + rule - top });
  canvas.y += rule - top + 1;
}

/** Tallest wrapped cell plus padding, never below the band's height. */
export async function rowHeight(
  canvas: RxCanvas, prefix: string, values: Record<string, string>, extra = 0,
): Promise<number> {
  let tallest = 0;
  for (const [column, value] of Object.entries(values)) {
    tallest = Math.max(tallest, await canvas.heightOf(`${prefix}Cell${column}`, value));
  }
  return Math.max(canvas.style("rowBand").height, tallest + extra + 2 * ROW_PADDING);
}

export async function drawCells(
  canvas: RxCanvas, prefix: string, values: Record<string, string>, height: number, banded: boolean,
): Promise<void> {
  if (banded) canvas.draw("rowBand", "", { y: canvas.y, height });
  for (const [column, value] of Object.entries(values)) {
    const name = `${prefix}Cell${column}`;
    canvas.draw(name, value, { y: canvas.y + ROW_PADDING, height: await canvas.heightOf(name, value) });
  }
}

/** Starts a new page (with the table header again) when `height` does not fit. */
export function ensureRoom(canvas: RxCanvas, height: number, prefix: string, columns: readonly string[]): void {
  if (canvas.fits(height)) return;
  canvas.newPage();
  drawHeader(canvas, prefix, columns);
}
