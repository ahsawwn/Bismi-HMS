import type { Template } from "@pdfme/common";

import { getLabReportData } from "@/features/labs/api/labReportApi";
import { getActiveTemplate, getPdfEngine } from "@/features/settings/api/pdfTemplateApi";
import { generatePdfBytes } from "../pdf";
import { isLabReportTemplate } from "../pdfPrepare";

const KIND = "lab_report_a4";

/** Draws one lab order with the template saved in Settings → Templates. */
export async function printLabReportPdf(labOrderId: number): Promise<Uint8Array> {
  const [saved, data] = await Promise.all([getActiveTemplate(KIND), getLabReportData(labOrderId)]);
  const template = JSON.parse(saved.templateJson) as Template;
  // Any other template would print its own sample patient instead of this one.
  if (!isLabReportTemplate(template)) {
    throw new Error("The saved lab report template is out of date. Reset it in Settings → Templates.");
  }
  return generatePdfBytes(template, data, saved.credit);
}

/** The report's bytes, or null while this kind is on the Rust builder. */
export async function generateLabReport(labOrderId: number): Promise<Uint8Array | null> {
  return (await getPdfEngine(KIND)) === "pdfme" ? printLabReportPdf(labOrderId) : null;
}
