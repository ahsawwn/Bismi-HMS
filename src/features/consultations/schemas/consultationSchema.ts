import { z } from "zod";

import { idSchema, isoDateSchema } from "@/shared/schemas/primitives";

export const consultationSchema = z.object({
  id: idSchema,
  visitId: idSchema,
  doctorId: idSchema,
  doctorName: z.string(),
  chiefComplaints: z.string().max(1000).nullable(),
  examinationNotes: z.string().max(2000).nullable(),
  diagnosis: z.string().max(1000).nullable(),
  advice: z.string().max(2000).nullable(),
  followUpOn: isoDateSchema.nullable(),
  completedAt: z.string().nullable(),
  createdAt: z.string(),
});

export type Consultation = z.infer<typeof consultationSchema>;

export const saveConsultationSchema = z.object({
  visitId: idSchema,
  doctorId: idSchema,
  chiefComplaints: z.string().max(1000).nullable(),
  examinationNotes: z.string().max(2000).nullable(),
  diagnosis: z.string().max(1000).nullable(),
  advice: z.string().max(2000).nullable(),
  followUpOn: isoDateSchema.nullable(),
  complete: z.boolean(),
  /** Lets a role in `vitals.waiver_roles` (admin by default) complete an OPD
   * consult without vitals; always audited server-side as `vitals.waived`. */
  vitalsWaiverReason: z.string().max(500).nullable().optional(),
});

export type SaveConsultationInput = z.infer<typeof saveConsultationSchema>;

export const printReadinessSchema = z.object({
  visitId: idSchema,
  ready: z.boolean(),
  consultationCompleted: z.boolean(),
  blockers: z.array(z.string()),
  lab: z.array(
    z.object({
      orderId: idSchema,
      testName: z.string(),
      status: z.enum(["pending", "completed", "refused"]),
      refused: z.boolean(),
      complete: z.boolean(),
    }),
  ),
});

export type PrintReadiness = z.infer<typeof printReadinessSchema>;
