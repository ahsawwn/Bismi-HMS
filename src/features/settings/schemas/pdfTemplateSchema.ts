import { z } from "zod";

export const pdfTemplateSchema = z.object({
  id: z.number().int().nonnegative(),
  kind: z.string().min(1),
  name: z.string().min(1),
  paperWidthMm: z.number().positive(),
  paperHeightMm: z.number().positive(),
  templateJson: z.string().min(1),
  isBuiltin: z.boolean(),
  isActive: z.boolean(),
  version: z.number().int().positive(),
  updatedAt: z.string(),
  updatedBy: z.number().int().nullable(),
  /** Developer credit for this kind at render time; null when off or excluded. */
  credit: z.string().nullable().optional(),
});

export const savePdfTemplateSchema = z.object({
  name: z.string().trim().min(1).max(120),
  paperWidthMm: z.number().positive(),
  paperHeightMm: z.number().positive(),
  templateJson: z.string().min(1),
});

export const createPdfTemplateSchema = z.object({
  kind: z.string().min(1),
  name: z.string().trim().min(1).max(120),
  paperWidthMm: z.number().positive(),
  paperHeightMm: z.number().positive(),
  templateJson: z.string().min(1),
});

export const duplicatePdfTemplateSchema = z.object({
  newName: z.string().trim().min(1).max(120),
});

export type PdfTemplate = z.infer<typeof pdfTemplateSchema>;
export type SavePdfTemplateInput = z.infer<typeof savePdfTemplateSchema>;
export type CreatePdfTemplateInput = z.infer<typeof createPdfTemplateSchema>;
export type DuplicatePdfTemplateInput = z.infer<typeof duplicatePdfTemplateSchema>;
