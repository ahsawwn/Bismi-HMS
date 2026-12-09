import { z } from "zod";

import { createPatientSchema } from "@/features/patients/schemas/patientSchema";
import { idSchema } from "@/shared/schemas/primitives";

/** A lab-created walk-in: no price or invoice fields are accepted from the client. */
export const labIntakeSchema = z.object({
  patient: createPatientSchema,
  testIds: z.array(idSchema),
  profileIds: z.array(idSchema),
  notes: z.string().max(500).nullable(),
  /** The answer to "This phone is used by …. Same person?" */
  existingPatientId: idSchema.nullable().optional(),
  allowSharedPhone: z.boolean().optional(),
}).refine((value) => value.testIds.length + value.profileIds.length > 0, {
  message: "Select at least one test or profile",
  path: ["testIds"],
});
export type LabIntakeInput = z.infer<typeof labIntakeSchema>;

export const labIntakeResultSchema = z.object({
  patientId: idSchema,
  visitId: idSchema,
  labOrderId: idSchema,
  handoffId: idSchema,
  reportingTime: z.string(),
  reportingAt: z.string(),
});
export type LabIntakeResult = z.infer<typeof labIntakeResultSchema>;
