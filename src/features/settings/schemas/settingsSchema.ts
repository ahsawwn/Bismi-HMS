import { z } from "zod";

import { isoDateSchema } from "@/shared/schemas/primitives";

export const settingEntrySchema = z.tuple([z.string(), z.string()]);
export const settingsMapSchema = z.array(settingEntrySchema).transform((entries) =>
  Object.fromEntries(entries) as Record<string, string>
);
export type SettingsMap = z.infer<typeof settingsMapSchema>;

export const settingsFormSchema = z.object({
  hospitalName: z.string().trim().min(1, "Hospital name is required").max(100),
  hospitalAddress: z.string().trim().max(200),
  hospitalPhone: z.string().trim().max(200),
  regNo: z.string().trim().max(200),
  gstNo: z.string().trim().max(200),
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
