import type { Font, Template } from "@pdfme/common";

import { loadPdfFonts } from "./pdfFonts";

export type PdfData = Record<string, unknown>;

/** pdfme inputs are flat; complex values are serialised for text fields. */
export function normalizePdfInput(data: PdfData): Record<string, string | number> {
  return Object.fromEntries(
    Object.entries(data).map(([key, value]) => [
      key,
      typeof value === "string" || typeof value === "number"
        ? value
        : value === null || value === undefined
          ? ""
          : JSON.stringify(value),
    ]),
  );
}

/** Lab templates carry row samples. Older saved ones do not and stay plain pdfme. */
export function isLabReportTemplate(template: Template): boolean {
  const names = new Set(template.schemas.flat().map((schema) => schema.name));
  return [
    "categoryBand", "profileName", "headTest", "cellTest", "cellResult", "cellUnit",
    "cellRef", "cellFlag", "continuedLabel",
  ].every((name) => names.has(name));
}

/** Prescription templates carry style samples that the A4 layout repeats per row. */
export function isPrescriptionTemplate(template: Template): boolean {
  const names = new Set(template.schemas.flat().map((schema) => schema.name));
  return ["rxSymbol", "cellMedicine", "cellGeneric", "rowBand", "signatureName", "continuedLabel"]
    .every((name) => names.has(name));
}

/** Statement templates carry visit/charge/payment row samples. */
export function isStatementTemplate(template: Template): boolean {
  const names = new Set(template.schemas.flat().map((schema) => schema.name));
  return ["visitBand", "chargeCellDescription", "payCellAmount", "netValue", "rowBand", "continuedLabel"]
    .every((name) => names.has(name));
}

/** The template, input and fonts pdfme should draw, shared by PDFs and the preview. */
export async function preparePdf(
  template: Template,
  data: PdfData,
): Promise<{ template: Template; input: Record<string, string | number>; font: Font }> {
  const font = await loadPdfFonts();
  if (isStatementTemplate(template)) {
    const { expandStatement } = await import("./statement/expand");
    return { ...(await expandStatement(template, data, font)), font };
  }
  if (isPrescriptionTemplate(template)) {
    const { expandPrescription } = await import("./prescription/expand");
    return { ...(await expandPrescription(template, data, font)), font };
  }
  if (!isLabReportTemplate(template)) return { template, input: normalizePdfInput(data), font };
  const { expandLabReport } = await import("./labReport/expand");
  return { ...(await expandLabReport(template, data, font)), font };
}
