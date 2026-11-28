import { z } from "zod";

import { createPatientSchema } from "@/features/patients/schemas/patientSchema";
import { idSchema } from "@/shared/schemas/primitives";

/** A lab-created walk-in: no price or invoice fields are accepted from the client. */
export const labIntakeSchema = z.object({
  patient: createPatientSchema,
  testIds: z.array(idSchema).min(1, "Select at least one test"),
  profileIds: z.array(idSchema),
  notes: z.string().max(500).nullable(),
});
export type LabIntakeInput = z.infer<typeof labIntakeSchema>;

export const labIntakeResultSchema = z.object({
  patientId: idSchema,
  visitId: idSchema,
  labOrderId: idSchema,
  handoffId: idSchema,
});
export type LabIntakeResult = z.infer<typeof labIntakeResultSchema>;
