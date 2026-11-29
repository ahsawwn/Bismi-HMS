import { z } from "zod";

import { isoDateSchema } from "@/shared/schemas/primitives";

export const settingEntrySchema = z.tuple([z.string(), z.string()]);
export const settingsMapSchema = z.array(settingEntrySchema).transform((entries) =>
  Object.fromEntries(entries) as Record<string, string>
);
export type SettingsMap = z.infer<typeof settingsMapSchema>;

export const settingsFormSchema = z.object({
  hospitalName: z.string().trim().min(1, "This field is required").max(100),
  hospitalAddress: z.string().trim().max(200),
  hospitalPhone: z.string().trim().max(200),
  altPhone: z.string().trim().max(200),
  email: z.string().trim().email("Enter a valid email address").or(z.literal("")),
  website: z.string().trim().max(200),
  regNo: z.string().trim().max(200),
  gstNo: z.string().trim().max(200),
  logoPath: z.string().trim().max(500),
  brandColor: z.string().regex(/^#[0-9a-fA-F]{6}$/, "Choose a brand colour"),
  timeZone: z.string().trim().min(1, "This field is required").max(64),
  businessCutover: z.string().regex(/^([01]\d|2[0-3]):[0-5]\d$/, "Use HH:MM"),
  invoicePrefix: z
    .string()
    .trim()
    .min(1, "Invoice prefix is required")
    .max(10)
    .regex(/^[a-zA-Z0-9]+$/, "Use letters and digits only"),
});
export type SettingsFormValues = z.infer<typeof settingsFormSchema>;

export const invoiceFormatSchema = z.enum(["80mm", "half-a4"]);
export type InvoiceFormat = z.infer<typeof invoiceFormatSchema>;

export const thermalHospitalFontSchema = z.enum(["regular", "bold", "double-height"]);
export type ThermalHospitalFont = z.infer<typeof thermalHospitalFontSchema>;

export const thermalPaperWidthSchema = z.enum(["80mm", "58mm"]);
export type ThermalPaperWidth = z.infer<typeof thermalPaperWidthSchema>;

export const printPreferencesSchema = z.object({
  autoTokenSlip: z.boolean(),
  autoInvoiceReceipt: z.boolean(),
  displayShowFullName: z.boolean(),
  invoiceFormat: invoiceFormatSchema,
});
export type PrintPreferences = z.infer<typeof printPreferencesSchema>;

export const printingFormSchema = z.object({
  autoTokenSlip: z.boolean(),
  autoInvoiceReceipt: z.boolean(),
  thermalPrinterName: z.string().trim().max(200),
  thermalLogoEnabled: z.boolean(),
  thermalHospitalFont: thermalHospitalFontSchema,
  thermalPaperWidth: thermalPaperWidthSchema,
  thermalLineGapDots: z.number().int().min(0, "Use 0-8 dots").max(8, "Use 0-8 dots"),
  thermalFooterMessage: z
    .string()
    .trim()
    .min(1, "Footer message is required")
    .max(100, "Footer must be 100 characters or fewer"),
  displayShowFullName: z.boolean(),
  displayMessage: z.string().trim().max(200),
  invoiceFormat: invoiceFormatSchema,
});
export type PrintingFormValues = z.infer<typeof printingFormSchema>;

export const serverFormSchema = z.object({
  enabled: z.boolean(),
  port: z.number().int().min(1).max(65535),
});
export type ServerFormValues = z.infer<typeof serverFormSchema>;

export const ivCatalogFormSchema = z.object({
  fluids: z.string().trim().max(2000),
  additives: z.string().trim().max(2000),
});
export type IvCatalogFormValues = z.infer<typeof ivCatalogFormSchema>;

export const nightPharmacySchema = z.object({
  defaults: z.string().trim().max(2000),
});
export type NightPharmacyFormValues = z.infer<typeof nightPharmacySchema>;

export const auditLogSchema = z.object({
  id: z.number().int(),
  eventType: z.string(),
  entity: z.string(),
  entityId: z.string().nullable(),
  summary: z.string(),
  actor: z.string().nullable(),
  createdAt: z.string(),
});
export type AuditLog = z.infer<typeof auditLogSchema>;

export const auditFilterSchema = z.object({
  actor: z.string().trim().max(100).optional(),
  eventType: z.string().trim().max(100).optional(),
  entity: z.string().trim().max(100).optional(),
  query: z.string().trim().max(200).optional(),
  dateFrom: isoDateSchema.optional(),
  dateTo: isoDateSchema.optional(),
  limit: z.number().int().min(1).max(1000).optional(),
});
export type AuditFilter = z.infer<typeof auditFilterSchema>;

export const restoreResultSchema = z.object({
  safetyBackup: z.string(),
});
export type RestoreResult = z.infer<typeof restoreResultSchema>;
