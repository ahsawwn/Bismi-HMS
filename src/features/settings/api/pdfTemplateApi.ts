import { z } from "zod";

import { apiCall } from "@/shared/lib/api";
import {
  pdfTemplateSchema,
  savePdfTemplateSchema,
  type PdfTemplate,
  type SavePdfTemplateInput,
} from "../schemas/pdfTemplateSchema";

export function listPdfTemplates(): Promise<PdfTemplate[]> {
  return apiCall("GET", "/list_pdf_templates", undefined, z.array(pdfTemplateSchema));
}

export function getPdfTemplate(kind: string): Promise<PdfTemplate> {
  return apiCall("GET", "/get_pdf_template", { kind }, pdfTemplateSchema);
}

export function getPdfEngine(): Promise<string> {
  return apiCall("GET", "/get_pdf_engine", undefined, z.string().min(1));
}

export function savePdfTemplate(
  kind: string,
  input: SavePdfTemplateInput,
): Promise<PdfTemplate> {
  return apiCall(
    "POST",
    "/save_pdf_template",
    { kind, input: savePdfTemplateSchema.parse(input) },
    pdfTemplateSchema,
  );
}

export function resetPdfTemplate(kind: string): Promise<PdfTemplate> {
  return apiCall("POST", "/reset_pdf_template", { kind }, pdfTemplateSchema);
}
