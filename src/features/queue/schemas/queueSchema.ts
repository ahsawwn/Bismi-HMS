import { z } from "zod";

import { businessDateSchema, idSchema } from "@/shared/schemas/primitives";

export const tokenStatusSchema = z.enum([
  "waiting",
  "in_consult",
  "done",
  "skipped",
  "cancelled",
]);

export type TokenStatus = z.infer<typeof tokenStatusSchema>;

export const visitTokenSchema = z.object({
  id: idSchema,
  visitId: idSchema,
  patientId: idSchema.nullable(),
  patientName: z.string(),
  doctorId: idSchema,
  doctorName: z.string(),
  tokenNumber: z.number().int().positive(),
  tokenLabel: z.string().min(1),
  businessDate: businessDateSchema,
  status: tokenStatusSchema,
  calledAt: z.string().nullable(),
  completedAt: z.string().nullable(),
  createdAt: z.string(),
});

export type VisitToken = z.infer<typeof visitTokenSchema>;

export const queueGroupSchema = z.object({
  doctorId: idSchema,
  doctorName: z.string(),
  specialty: z.string().nullable(),
  waiting: z.array(visitTokenSchema),
  inConsult: visitTokenSchema.nullable(),
  recentlyDone: z.array(visitTokenSchema),
  skipped: z.array(visitTokenSchema),
});
export type QueueGroup = z.infer<typeof queueGroupSchema>;

/** UI-facing inputs; the API layer converts them to the wire contract. */
export const queueFilterSchema = z.object({
  businessDate: businessDateSchema,
  doctorId: idSchema.nullable(),
});
export type QueueFilter = z.infer<typeof queueFilterSchema>;

export const issueTokenInputSchema = z.object({
  visitId: idSchema,
  doctorId: idSchema,
  businessDate: businessDateSchema,
});
export type IssueTokenInput = z.infer<typeof issueTokenInputSchema>;

/** Snake_case request bodies expected by the Tauri commands. */
export const issueTokenBodySchema = z.object({
  input: z.object({
    visit_id: idSchema,
    doctor_id: idSchema,
    business_date: businessDateSchema,
  }),
});

export const queueQueryBodySchema = z.object({
  business_date: businessDateSchema,
  doctor_id: idSchema.nullable().optional(),
});

export const callNextTokenInputSchema = z.object({
  doctorId: idSchema,
  businessDate: businessDateSchema,
});
export type CallNextTokenInput = z.infer<typeof callNextTokenInputSchema>;

export const callNextTokenBodySchema = z.object({
  doctor_id: idSchema,
  business_date: businessDateSchema,
});

export const setTokenStatusInputSchema = z.object({
  id: idSchema,
  status: tokenStatusSchema,
});
export type SetTokenStatusInput = z.infer<typeof setTokenStatusInputSchema>;

export const setTokenStatusBodySchema = z.object({
  id: idSchema,
  status: tokenStatusSchema,
});

export const cancelTokenInputSchema = z.object({
  id: idSchema,
  reason: z.string().trim().min(1, "Cancellation reason is required").max(200),
});
export type CancelTokenInput = z.infer<typeof cancelTokenInputSchema>;

export const cancelTokenBodySchema = z.object({ id: idSchema, reason: z.string().min(1) });

export const queueDisplaySchema = z.object({
  businessDate: businessDateSchema,
  message: z.string(),
  showFullName: z.boolean(),
  items: z.array(
    z.object({
      tokenLabel: z.string(),
      patientName: z.string(),
      doctorName: z.string(),
      status: tokenStatusSchema,
    }),
  ),
});

export type QueueDisplay = z.infer<typeof queueDisplaySchema>;
