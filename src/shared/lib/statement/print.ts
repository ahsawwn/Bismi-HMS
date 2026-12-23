import type { Template } from "@pdfme/common";

import { getActiveTemplate, getPdfEngine } from "@/features/settings/api/pdfTemplateApi";
import { apiCall } from "../api";
import { generatePdfBytes } from "../pdf";
import { isStatementTemplate } from "../pdfPrepare";
import { statementDataSchema } from "./data";

const KIND = "patient_statement_a4";

function getPatientStatementData(patientId: number, fromDate: string, toDate: string) {
  const input = { patientId, fromDate, toDate };
  return apiCall("POST", "/get_patient_statement_data", { input }, statementDataSchema);
}

/** Draws a patient's statement with the template saved in Settings → Templates. */
export async function printStatementPdf(patientId: number, fromDate: string, toDate: string) {
  const [saved, data] = await Promise.all([
    getActiveTemplate(KIND),
    getPatientStatementData(patientId, fromDate, toDate),
  ]);
  const template = JSON.parse(saved.templateJson) as Template;
  if (!isStatementTemplate(template)) {
    throw new Error("The saved statement template is out of date. Reset it in Settings → Templates.");
  }
  return generatePdfBytes(template, data, saved.credit);
}

/** The statement's bytes, or null while this kind is on the Rust builder. */
export async function generateStatement(
  patientId: number, fromDate: string, toDate: string,
): Promise<Uint8Array | null> {
  return (await getPdfEngine(KIND)) === "pdfme" ? printStatementPdf(patientId, fromDate, toDate) : null;
}
