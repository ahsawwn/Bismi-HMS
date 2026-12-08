import { z } from "zod";

export const printKindSchema = z.enum([
  "lab_report",
  "prescription",
  "invoice",
  "packet",
  "billing_handoff",
]);
export const printStatusSchema = z.enum(["pending", "approved", "rejected", "printed"]);

export const printRequestSchema = z.object({
  id: z.number().int().positive(),
  visitId: z.number().int().positive(),
  labOrderId: z.number().int().positive().nullable(),
  kind: printKindSchema,
  requestedBy: z.string(),
  status: printStatusSchema,
  reason: z.string().nullable(),
  createdAt: z.string(),
  resolvedAt: z.string().nullable(),
  resolvedBy: z.string().nullable(),
  printedAt: z.string().nullable(),
  patientName: z.string(),
  patientCnic: z.string().nullable(),
  doctorName: z.string().nullable(),
  tokenLabel: z.string().nullable(),
});

/** A finished consult whose prescription nobody has sent to the inbox yet. */
export const readyPrescriptionSchema = z.object({
  visitId: z.number().int().positive(),
  patientName: z.string(),
  patientCnic: z.string().nullable(),
  doctorName: z.string().nullable(),
  tokenLabel: z.string().nullable(),
  prescribedAt: z.string(),
});

export const requestPrintSchema = z.object({
  visitId: z.number().int().positive(),
  labOrderId: z.number().int().positive().nullable().optional(),
  kind: printKindSchema,
});

export const rejectPrintRequestSchema = z.object({
  reason: z.string().trim().min(5, "Give a reason of at least 5 characters").max(500),
});

export type PrintKind = z.infer<typeof printKindSchema>;
export type PrintRequest = z.infer<typeof printRequestSchema>;
export type ReadyPrescription = z.infer<typeof readyPrescriptionSchema>;
export type RequestPrintInput = z.infer<typeof requestPrintSchema>;
export type RejectPrintRequestInput = z.infer<typeof rejectPrintRequestSchema>;

/** "T-004 · Dr Ayesha · Visit #12"; a visit may have neither of the first two. */
export function visitLine(visit: {
  visitId: number;
  tokenLabel: string | null;
  doctorName: string | null;
}): string {
  return [visit.tokenLabel, visit.doctorName, `Visit #${visit.visitId}`].filter(Boolean).join(" · ");
}

export const PRINT_KIND_LABELS: Record<PrintKind, string> = {
  lab_report: "Lab report",
  prescription: "Prescription",
  invoice: "Invoice",
  packet: "Print packet",
  billing_handoff: "Billing handoff",
};
