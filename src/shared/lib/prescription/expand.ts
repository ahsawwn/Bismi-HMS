import type { Font, Template } from "@pdfme/common";

import { RxCanvas } from "./canvas";
import { dayLabel, headerFields, parsePrescriptionPrint, withTitle, type PrescriptionPrint } from "./data";
import { drawMedicines } from "./table";

/** Fields that are placed by this layout rather than printed where they sit. */
const SAMPLES = new Set([
  "showHospitalHeader", "vitalsBox", "vitalsText", "headerName", "headerTagline", "headerRule", "qrCode",
  "allergyBox", "allergyText", "redFlagBox", "redFlagText",
  "sectionLabel", "complaintsText", "diagnosisText", "rxSymbol",
  "headNo", "headMedicine", "headDosage", "headFrequency", "headDuration", "headNotes", "headRule",
  "rowBand", "cellNo", "cellMedicine", "cellDosage", "cellFrequency", "cellDuration", "cellNotes",
  "cellGeneric", "cellPurpose", "cellInstructions", "emptyMedicines", "listText", "adviceText",
  "followUpBox", "followUpText", "continuedLabel", "signatureLine", "signatureName", "signaturePmdc",
  "signatureSpecialty", "pageFooter", "footerRedFlagText", "validityFooter",
]);
const SECTION_GAP = 3;
const SIGNING_SPACE = 8;

function drawFirstPage(canvas: RxCanvas, template: Template, data: PrescriptionPrint): void {
  const fields = headerFields(data);
  for (const schema of template.schemas.flat()) {
    if (SAMPLES.has(schema.name)) continue;
    canvas.draw(schema.name, fields[schema.name] ?? String(schema.content ?? ""));
  }
  const toggle = String(canvas.style("showHospitalHeader").content ?? "").trim().toLowerCase();
  if (toggle !== "true") return;
  canvas.draw("headerName", data.hospitalName);
  canvas.draw("headerTagline", String(canvas.style("headerTagline").content ?? "Prescription"));
  canvas.draw("headerRule", "");
}

/** A label and its text, kept together; skipped entirely when there is no text. */
async function section(canvas: RxCanvas, label: string, name: string, value: string | null) {
  if (!value) return;
  const labelHeight = canvas.style("sectionLabel").height;
  const height = await canvas.heightOf(name, value);
  if (!canvas.fits(labelHeight + height)) canvas.newPage();
  canvas.draw("sectionLabel", label, { y: canvas.y });
  canvas.draw(name, value, { y: canvas.y + labelHeight, height });
  canvas.y += labelHeight + height + SECTION_GAP;
}

/** Below the patient block, above the sections. Templates saved before the
 * vitals box existed print the line in the section-label style instead. */
async function drawVitals(canvas: RxCanvas, line: string | null): Promise<void> {
  if (!line) return;
  if (!canvas.has("vitalsText")) {
    canvas.draw("sectionLabel", line, { y: canvas.y });
    canvas.y += canvas.style("sectionLabel").height + SECTION_GAP;
    return;
  }
  const box = canvas.has("vitalsBox") ? canvas.style("vitalsBox") : null;
  const text = canvas.style("vitalsText");
  const inset = box ? text.position.y - box.position.y : 0;
  const height = await canvas.heightOf("vitalsText", line);
  const boxHeight = Math.max(box?.height ?? 0, height + inset * 2);
  if (box) canvas.draw("vitalsBox", "", { y: canvas.y, height: boxHeight });
  canvas.draw("vitalsText", line, { y: canvas.y + inset, height });
  canvas.y += boxHeight + SECTION_GAP;
}

/** A tinted box with one line of text; skipped on an older saved template
 * that lacks the box, or entirely when there is nothing to show — the same
 * pattern `drawVitals` already uses for `vitalsBox`/`vitalsText`. */
async function drawFlagBox(canvas: RxCanvas, boxName: string, textName: string, line: string | null): Promise<void> {
  if (!line || !canvas.has(boxName) || !canvas.has(textName)) return;
  const box = canvas.style(boxName);
  const text = canvas.style(textName);
  const inset = text.position.y - box.position.y;
  const height = await canvas.heightOf(textName, line);
  const boxHeight = Math.max(box.height, height + inset * 2);
  canvas.draw(boxName, "", { y: canvas.y, height: boxHeight });
  canvas.draw(textName, line, { y: canvas.y + inset, height });
  canvas.y += boxHeight + SECTION_GAP;
}

function drawRx(canvas: RxCanvas): void {
  const rx = canvas.style("rxSymbol");
  canvas.y = Math.max(canvas.y, rx.position.y);
  canvas.draw("rxSymbol", String(rx.content ?? "℞"), { y: canvas.y });
  canvas.y += rx.height;
}

function drawFollowUp(canvas: RxCanvas, followUpOn: string | null): void {
  if (!followUpOn) return;
  const box = canvas.style("followUpBox");
  const offset = canvas.style("followUpText").position.y - box.position.y;
  if (!canvas.fits(box.height)) canvas.newPage();
  canvas.draw("followUpBox", "", { y: canvas.y });
  canvas.draw("followUpText", `Follow-up: ${dayLabel(followUpOn)}`, { y: canvas.y + offset });
  canvas.y += box.height + SECTION_GAP;
}

/** Only on the last page; a page that is too full hands it to a new one. The
 * whole block floats up to just below the content instead of always sitting at
 * its template position — a short page after an overflow signs right under its
 * own content rather than leaving a near-empty page above a bottom-pinned block. */
function drawSignature(canvas: RxCanvas, data: PrescriptionPrint): void {
  const anchor = canvas.style("signatureLine").position.y;
  if (canvas.y > anchor - SIGNING_SPACE) canvas.newPage();
  const top = Math.min(anchor, canvas.y + SIGNING_SPACE);
  const delta = top - anchor;
  const at = (name: string) => canvas.style(name).position.y + delta;
  // Anti-forgery verification QR, beside the signature — never on page 1 (the letterhead
  // reserve / printer margin), and never on a page that isn't the last one.
  if (data.qrDataUri) canvas.draw("qrCode", data.qrDataUri, { y: at("qrCode") });
  canvas.draw("signatureLine", "", { y: top });
  if (data.doctorName) canvas.draw("signatureName", withTitle(data.doctorName), { y: at("signatureName") });
  const below = [
    ["signaturePmdc", data.doctorPmdc ? `PMDC: ${data.doctorPmdc}` : null],
    ["signatureSpecialty", data.doctorSpecialty],
  ] as const;
  // Lines without a value close up, so the block never shows a gap.
  const slots = below.map(([name]) => at(name));
  below.filter(([, value]) => value).forEach(([name, value], index) => {
    canvas.draw(name, value as string, { y: slots[index] });
  });
}

/**
 * Shortens text word-by-word (with a trailing "…") until it measures within the box's own
 * single line — rather than assuming a fixed character count, which depends on the font and
 * the actual characters typed. `footerRedFlagText` is a fixed one-line box (never grows to a
 * second line like the lab report's `footerExtra`, which has room for one): an admin-typed
 * `prescription.default_red_flag_text` up to its 300-char Settings cap must still fit it,
 * never overflow into `validityFooter`/the page-number line below.
 */
async function fitOneLine(canvas: RxCanvas, name: string, text: string): Promise<string> {
  if (!canvas.has(name)) return text;
  const line = canvas.style(name).height;
  if ((await canvas.heightOf(name, text)) <= line + 0.01) return text;
  const words = text.split(/\s+/).filter(Boolean);
  while (words.length > 1) {
    words.pop();
    const candidate = `${words.join(" ")}…`;
    if ((await canvas.heightOf(name, candidate)) <= line + 0.01) return candidate;
  }
  return `${words[0] ?? ""}…`;
}

/** "Page X of Y", plus the always-on red-flag disclaimer and validity note,
 * on every page — no generation stamp (docs/pdf-design-system.md). */
async function drawFooters(canvas: RxCanvas, data: PrescriptionPrint): Promise<void> {
  const total = canvas.pages.length;
  const validity = `Valid for ${data.validDays} days from issue · Not valid without doctor's signature`;
  const redFlagText = await fitOneLine(canvas, "footerRedFlagText", data.defaultRedFlagText);
  canvas.pages.forEach((_, page) => {
    canvas.draw("pageFooter", `Page ${page + 1} of ${total}`, {}, page);
    canvas.draw("footerRedFlagText", redFlagText, {}, page);
    canvas.draw("validityFooter", validity, {}, page);
  });
}

/** Turns the designer template plus prescription data into finished pages. */
export async function expandPrescription(
  template: Template,
  raw: Record<string, unknown>,
  font: Font,
): Promise<{ template: Template; input: Record<string, string> }> {
  const data = parsePrescriptionPrint(raw);
  const canvas = new RxCanvas(template, font);
  drawFirstPage(canvas, template, data);
  canvas.y = canvas.style("sectionLabel").position.y;
  // Safety-critical, so above everything else: allergies, then red flags.
  await drawFlagBox(canvas, "allergyBox", "allergyText", data.allergies && `Allergies: ${data.allergies}`);
  await drawFlagBox(canvas, "redFlagBox", "redFlagText", data.redFlags);
  await drawVitals(canvas, data.vitalsLine);
  const ob = data.obstetrics;
  const obLine = ob && [`Gravida/Para: ${ob.obstetricCode}`, ob.gestation && `Gestation: ${ob.gestation}`,
    ob.edd && `EDD: ${dayLabel(ob.edd)}`].filter(Boolean).join("   ·   ");
  await section(canvas, "OBSTETRIC:", "complaintsText", obLine || null);
  await section(canvas, "CHIEF COMPLAINTS:", "complaintsText", data.complaints);
  await section(canvas, "DIAGNOSIS:", "diagnosisText", data.diagnosis);
  drawRx(canvas);
  await drawMedicines(canvas, data.items);
  canvas.y += SECTION_GAP + 1;
  const cautions = (ob?.pregnancyCautions ?? []).map((line) => `!  ${line}`).join("\n");
  await section(canvas, "PREGNANCY CAUTIONS:", "listText", cautions || null);
  const list = data.investigations.map((name) => `•  ${name}`).join("\n");
  await section(canvas, "INVESTIGATIONS ADVISED:", "listText", list || null);
  await section(canvas, "ADVICE:", "adviceText", data.advice);
  const plan = [ob?.nextAncOn && `Next ANC visit: ${dayLabel(ob.nextAncOn)}`,
    ob?.ultrasoundAdvised && `Ultrasound advised: ${ob.ultrasoundAdvised}`].filter(Boolean).join("\n");
  await section(canvas, "ANTENATAL PLAN:", "listText", plan || null);
  drawFollowUp(canvas, data.followUpOn);
  drawSignature(canvas, data);
  await drawFooters(canvas, data);
  return { template: { ...template, schemas: canvas.pages }, input: canvas.input };
}
