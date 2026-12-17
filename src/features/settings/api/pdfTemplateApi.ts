import { z } from "zod";

import { apiCall } from "@/shared/lib/api";
import {
  pdfTemplateSchema,
  savePdfTemplateSchema,
  type CreatePdfTemplateInput,
  type DuplicatePdfTemplateInput,
  type PdfTemplate,
  type SavePdfTemplateInput,
} from "../schemas/pdfTemplateSchema";

export function listTemplates(): Promise<PdfTemplate[]> {
  return apiCall("GET", "/list_templates", undefined, z.array(pdfTemplateSchema));
}

export function getTemplate(id: number): Promise<PdfTemplate> {
  return apiCall("GET", "/get_template", { id }, pdfTemplateSchema);
}

export function getActiveTemplate(kind: string): Promise<PdfTemplate> {
  return apiCall("GET", "/get_active_template", { kind }, pdfTemplateSchema);
}

export function createTemplate(input: CreatePdfTemplateInput): Promise<PdfTemplate> {
  return apiCall("POST", "/create_template", { input }, pdfTemplateSchema);
}

export function updateTemplate(
  id: number,
  input: SavePdfTemplateInput,
): Promise<PdfTemplate> {
  return apiCall(
    "POST",
    "/update_template",
    { id, input: savePdfTemplateSchema.parse(input) },
    pdfTemplateSchema,
  );
}

export function duplicateTemplate(
  id: number,
  input: DuplicatePdfTemplateInput,
): Promise<PdfTemplate> {
  return apiCall("POST", "/duplicate_template", { id, input }, pdfTemplateSchema);
}

export function deleteTemplate(id: number): Promise<void> {
  return apiCall("POST", "/delete_template", { id });
}

export function setActiveTemplate(id: number): Promise<PdfTemplate> {
  return apiCall("POST", "/set_active_template", { id }, pdfTemplateSchema);
}

export function resetTemplateToBuiltin(id: number): Promise<PdfTemplate> {
  return apiCall("POST", "/reset_template_to_builtin", { id }, pdfTemplateSchema);
}

export function importTemplateJson(input: CreatePdfTemplateInput): Promise<PdfTemplate> {
  return apiCall("POST", "/import_template_json", { input }, pdfTemplateSchema);
}

export function exportTemplateJson(id: number): Promise<string> {
  return apiCall("GET", "/export_template_json", { id }, z.string());
}

export function reloadBuiltinTemplates(): Promise<number> {
  return apiCall("POST", "/reload_builtin_templates", undefined, z.number().int().nonnegative());
}

export function getPdfEngine(kind?: string): Promise<string> {
  return apiCall("GET", "/get_pdf_engine", kind ? { kind } : undefined, z.string().min(1));
}

export function listPdfEngines(): Promise<Record<string, string>> {
  return apiCall("GET", "/list_pdf_engines", undefined, z.record(z.string(), z.string()));
}

export function setPdfEngine(kind: string, engine: string): Promise<string> {
  return apiCall("POST", "/set_pdf_engine", { kind, engine }, z.string().min(1));
}
