import type { Template } from "@pdfme/common";

import { getPrescriptionPrintData } from "@/features/prescriptions/api/prescriptionPrintApi";
import { getActiveTemplate, getPdfEngine } from "@/features/settings/api/pdfTemplateApi";
import { generatePdfBytes } from "../pdf";
import { isPrescriptionTemplate } from "../pdfPrepare";

const KIND = "prescription_a4";

/** Draws a visit's newest prescription with the template saved in Settings → Templates. */
export async function printPrescriptionPdf(visitId: number): Promise<Uint8Array> {
  const [saved, data] = await Promise.all([getActiveTemplate(KIND), getPrescriptionPrintData(visitId)]);
  const template = JSON.parse(saved.templateJson) as Template;
  // An older saved template would print its own sample patient instead of this one.
  if (!isPrescriptionTemplate(template)) {
    throw new Error("The saved prescription template is out of date. Reset it in Settings → Templates.");
  }
  return generatePdfBytes(template, data, saved.credit);
}

/** The prescription's bytes, or null while this kind is on the Rust builder. */
export async function generatePrescription(visitId: number): Promise<Uint8Array | null> {
  return (await getPdfEngine(KIND)) === "pdfme" ? printPrescriptionPdf(visitId) : null;
}
