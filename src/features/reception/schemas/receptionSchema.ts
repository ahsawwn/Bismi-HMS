import { z } from "zod";

import { visitTokenSchema } from "@/features/queue/schemas/queueSchema";
import { visitSchema } from "@/features/visits/schemas/visitSchema";
import { idSchema } from "@/shared/schemas/primitives";

export const newReceptionVisitInputSchema = z.object({
  patientId: idSchema,
  doctorId: idSchema,
  notes: z.string().max(500).nullable(),
});
export type NewReceptionVisitInput = z.infer<typeof newReceptionVisitInputSchema>;

export const receptionVisitResultSchema = z.object({
  visit: visitSchema,
  token: visitTokenSchema,
});
export type ReceptionVisitResult = z.infer<typeof receptionVisitResultSchema>;

export const receptionVisitBodySchema = z.object({
  input: z.object({
    patient_id: idSchema,
    doctor_id: idSchema,
    notes: z.string().max(500).nullable(),
  }),
});
