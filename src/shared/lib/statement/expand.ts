import type { Font, Template } from "@pdfme/common";

import { formatPdfMoney } from "../utils";
import { RxCanvas } from "../prescription/canvas";
import { dayLabel } from "../prescription/data";
import { headerFields, statementDataSchema, type StatementData } from "./data";
import {
  CHARGE_COLUMNS, PAYMENT_COLUMNS, drawCells, drawHeader, ensureRoom, rowHeight,
} from "./tables";

const SECTION_GAP = 4;
/** Fields placed by this layout rather than printed where they sit. */
const LAYOUT = /^(showHospitalHeader|header(Name|Tagline|Rule)|sectionLabel|charge(Head|Cell)|pay(Head|Cell)|visit(Band|Text|Balance)|rowBand|emptyText|reversalNote|net(Rule|Label|Value)|continuedLabel|pageFooter)/;

function drawFirstPage(canvas: RxCanvas, template: Template, data: StatementData): void {
  const fields = headerFields(data, formatPdfMoney);
  for (const schema of template.schemas.flat()) {
    if (LAYOUT.test(schema.name)) continue;
    canvas.draw(schema.name, fields[schema.name] ?? String(schema.content ?? ""));
  }
  const toggle = String(canvas.style("showHospitalHeader").content ?? "").trim().toLowerCase();
  if (toggle !== "true") return;
  canvas.draw("headerName", data.hospitalName);
  canvas.draw("headerTagline", String(canvas.style("headerTagline").content ?? "Patient statement"));
  canvas.draw("headerRule", "");
}

function sectionLabel(canvas: RxCanvas, label: string, after: number): void {
  const height = canvas.style("sectionLabel").height;
  if (!canvas.fits(height + after)) canvas.newPage();
  canvas.draw("sectionLabel", label, { y: canvas.y });
  canvas.y += height + 1;
}

function empty(canvas: RxCanvas, message: string): void {
  canvas.draw("emptyText", message, { y: canvas.y + 1 });
  canvas.y += canvas.style("rowBand").height;
}

function drawVisitHeading(canvas: RxCanvas, heading: string, due: string): void {
  const offset = canvas.style("visitText").position.y - canvas.style("visitBand").position.y;
  canvas.draw("visitBand", "", { y: canvas.y });
  canvas.draw("visitText", heading, { y: canvas.y + offset });
  canvas.draw("visitBalance", due, { y: canvas.y + offset });
  canvas.y += canvas.style("visitBand").height;
}

async function drawCharges(canvas: RxCanvas, data: StatementData): Promise<void> {
  const band = canvas.style("visitBand").height;
  sectionLabel(canvas, "CHARGES", 2 * band);
  drawHeader(canvas, "charge", CHARGE_COLUMNS);
  if (data.visits.length === 0) return empty(canvas, "No charges in this period.");
  for (const visit of data.visits) {
    const rows = visit.charges.map((charge) => ({
      Description: charge.description,
      Amount: formatPdfMoney(charge.amountPaise),
      Paid: formatPdfMoney(charge.paidPaise),
      Balance: formatPdfMoney(charge.balancePaise),
    }));
    // A visit heading never sits alone at the bottom of a page.
    const first = rows.length ? await rowHeight(canvas, "charge", rows[0]) : 0;
    ensureRoom(canvas, band + first, "charge", CHARGE_COLUMNS);
    const heading = [visit.label, dayLabel(visit.businessDate), visit.doctorName].filter(Boolean).join(" · ");
    const due = visit.balancePaise > 0 ? `Due ${formatPdfMoney(visit.balancePaise)}` : "Paid";
    drawVisitHeading(canvas, heading, due);
    for (const [index, values] of rows.entries()) {
      const height = await rowHeight(canvas, "charge", values);
      const pages = canvas.pages.length;
      ensureRoom(canvas, height + (index > 0 ? band : 0), "charge", CHARGE_COLUMNS);
      // A visit cut by a page break is named again above its remaining charges.
      if (canvas.pages.length !== pages) drawVisitHeading(canvas, `${heading} (continued)`, due);
      await drawCells(canvas, "charge", values, height, index % 2 === 1);
      canvas.y += height;
    }
  }
}

async function drawPayments(canvas: RxCanvas, data: StatementData): Promise<void> {
  canvas.y += SECTION_GAP;
  sectionLabel(canvas, "PAYMENTS", 2 * canvas.style("rowBand").height);
  drawHeader(canvas, "pay", PAYMENT_COLUMNS);
  if (data.payments.length === 0) return empty(canvas, "No payments on these charges.");
  const note = canvas.style("reversalNote");
  for (const [index, payment] of data.payments.entries()) {
    const values = {
      Date: dayLabel(payment.businessDate),
      Method: payment.method,
      Charge: payment.chargeDescription,
      Reference: payment.reference ?? "—",
      Amount: formatPdfMoney(payment.amountPaise),
    };
    const height = await rowHeight(canvas, "pay", values, payment.reversal ? note.height : 0);
    ensureRoom(canvas, height, "pay", PAYMENT_COLUMNS);
    await drawCells(canvas, "pay", values, height, index % 2 === 1);
    if (payment.reversal) {
      canvas.draw("reversalNote", String(note.content ?? ""), { y: canvas.y + height - note.height - 1 });
    }
    canvas.y += height;
  }
}

function drawNet(canvas: RxCanvas, outstandingPaise: number): void {
  const value = canvas.style("netValue");
  // Older templates draw a rule above the figure; the design system has none.
  const offset = canvas.has("netRule") ? value.position.y - canvas.style("netRule").position.y : 0;
  canvas.y += SECTION_GAP;
  if (!canvas.fits(offset + value.height)) canvas.newPage();
  canvas.draw("netRule", "", { y: canvas.y });
  canvas.draw("netLabel", String(canvas.style("netLabel").content ?? "Net balance due"), { y: canvas.y + offset });
  canvas.draw("netValue", formatPdfMoney(outstandingPaise), { y: canvas.y + offset });
  canvas.y += offset + value.height;
}

/** "Page X of Y" only: no generation stamp (docs/pdf-design-system.md). */
function drawFooters(canvas: RxCanvas): void {
  const total = canvas.pages.length;
  canvas.pages.forEach((_, page) => {
    canvas.draw("pageFooter", `Page ${page + 1} of ${total}`, {}, page);
  });
}

/** Turns the designer template plus statement data into finished pages. */
export async function expandStatement(
  template: Template,
  raw: Record<string, unknown>,
  font: Font,
): Promise<{ template: Template; input: Record<string, string> }> {
  const data = statementDataSchema.parse(raw);
  const canvas = new RxCanvas(template, font);
  drawFirstPage(canvas, template, data);
  canvas.y = canvas.style("sectionLabel").position.y;
  await drawCharges(canvas, data);
  await drawPayments(canvas, data);
  drawNet(canvas, data.outstandingPaise);
  drawFooters(canvas);
  return { template: { ...template, schemas: canvas.pages }, input: canvas.input };
}
