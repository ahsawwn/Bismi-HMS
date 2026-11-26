import { z } from "zod";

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

export const restoreResultSchema = z.object({
  safetyBackup: z.string(),
});
export type RestoreResult = z.infer<typeof restoreResultSchema>;
