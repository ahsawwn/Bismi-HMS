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
  pathologistName: z.string(),
  pathologistPmdc: z.string(),
  showPriorResults: z.boolean(),
  priorResultsCount: z.number().int().min(1).max(10),
  accreditationText: z.string(),
  reportFooterExtra: z.string(),
});
export type PrintPreferences = z.infer<typeof printPreferencesSchema>;

/// A document kind can only be sent to the targets it actually supports:
/// an ESC/POS-only 80mm slip can never go to an arbitrary A4 printer.
export const printerTargetSchema = z.enum(["thermal", "desk", "none"]);
export type PrinterTarget = z.infer<typeof printerTargetSchema>;

export interface RoutingKind {
  kind: string;
  label: string;
  allowed: PrinterTarget[];
}

/** Mirrors `models::printer::ROUTING_KINDS` in the Rust backend exactly. */
export const ROUTING_KINDS: readonly RoutingKind[] = [
  { kind: "token_80mm", label: "Token slip (80mm)", allowed: ["thermal", "none"] },
  { kind: "iv_slip", label: "IV slip (80mm)", allowed: ["thermal", "none"] },
  { kind: "walkin_lab_receipt", label: "Walk-in lab receipt (80mm)", allowed: ["thermal", "none"] },
  { kind: "blood_issue_slip", label: "Blood issue slip (80mm)", allowed: ["thermal", "none"] },
  { kind: "ot_booking_slip", label: "OT booking slip (80mm)", allowed: ["thermal", "none"] },
  { kind: "invoice", label: "Invoice receipt", allowed: ["thermal", "desk", "none"] },
  { kind: "prescription", label: "Prescription (A4)", allowed: ["desk", "none"] },
  { kind: "lab_report", label: "Lab report (A4)", allowed: ["desk", "none"] },
  { kind: "packet", label: "Report packet (A4)", allowed: ["desk", "none"] },
];

export const printerStatusSchema = z.enum(["ready", "offline", "paused", "error", "unknown"]);
export type PrinterStatus = z.infer<typeof printerStatusSchema>;

export const printerInfoSchema = z.object({
  name: z.string(),
  isDefault: z.boolean(),
  status: printerStatusSchema,
  driverName: z.string(),
  portName: z.string(),
});
export type PrinterInfo = z.infer<typeof printerInfoSchema>;

export const printerListResultSchema = z.object({
  printers: z.array(printerInfoSchema),
  error: z.string().nullable(),
  configuredThermal: z.string().nullable(),
  configuredDesk: z.string().nullable(),
  thermalFound: z.boolean(),
  deskFound: z.boolean(),
});
export type PrinterListResult = z.infer<typeof printerListResultSchema>;

export const testPrintResultSchema = z.object({
  printerName: z.string(),
  message: z.string(),
});
export type TestPrintResult = z.infer<typeof testPrintResultSchema>;

export const printRoutingSchema = z.record(z.string(), printerTargetSchema);
export type PrintRouting = z.infer<typeof printRoutingSchema>;

export const printingFormSchema = z.object({
  autoTokenSlip: z.boolean(),
  autoInvoiceReceipt: z.boolean(),
  thermalPrinterName: z.string().trim().max(200),
  deskPrinterName: z.string().trim().max(200),
  routing: printRoutingSchema,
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

/** 10/8, 172.16/12 or 192.168/16 — mirrors `lan_guard::validate_override`. */
export function isPrivateIpv4(value: string): boolean {
  const match = /^(\d{1,3})\.(\d{1,3})\.(\d{1,3})\.(\d{1,3})$/.exec(value);
  if (!match) return false;
  const [a, b, c, d] = match.slice(1).map(Number);
  if ([a, b, c, d].some((octet) => octet > 255)) return false;
  return a === 10 || (a === 172 && b >= 16 && b <= 31) || (a === 192 && b === 168);
}

export const serverFormSchema = z.object({
  enabled: z.boolean(),
  port: z.number().int().min(1).max(65535),
  lanOverrideIp: z
    .string()
    .trim()
    .refine((value) => value === "" || isPrivateIpv4(value), {
      message: "Use a private IPv4 address such as 192.168.1.10, or leave blank",
    }),
});
export type ServerFormValues = z.infer<typeof serverFormSchema>;

export const ivCatalogFormSchema = z.object({
  fluids: z.string().trim().max(2000),
  additives: z.string().trim().max(2000),
});
export type IvCatalogFormValues = z.infer<typeof ivCatalogFormSchema>;

const clockTime = z.string().regex(/^([01]\d|2[0-3]):[0-5]\d$/, "Use HH:MM (24-hour)");

/** Night pharmacy hours. The night must cross midnight (open after close). */
export const nightPharmacySchema = z
  .object({
    openTime: clockTime,
    closeTime: clockTime,
    autoOpen: z.boolean(),
    autoClose: z.boolean(),
  })
  .refine((value) => value.openTime > value.closeTime, {
    path: ["openTime"],
    message: "Opening must be later in the day than closing (e.g. 23:00 → 08:00)",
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

/** Admin-only LAN diagnostics; `effectiveIp` null ⇒ only this PC can connect. */
export const lanInfoSchema = z.object({
  detectedIps: z.array(z.string()),
  overrideIp: z.string(),
  effectiveIp: z.string().nullable(),
});
export type LanInfo = z.infer<typeof lanInfoSchema>;
