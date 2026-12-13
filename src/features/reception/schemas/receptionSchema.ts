import { z } from "zod";

import { createPatientSchema } from "@/features/patients/schemas/patientSchema";
import { visitTokenSchema } from "@/features/queue/schemas/queueSchema";
import { visitSchema } from "@/features/visits/schemas/visitSchema";
import { idSchema } from "@/shared/schemas/primitives";

/** The visit half of the desk form; the patient is found or created beside it. */
export const visitFormSchema = z.object({
  doctorId: idSchema,
  notes: z.string().max(500).nullable(),
  /** A home visit: its fee earns the doctor's home-visit share (doctor must allow it). */
  homeVisit: z.boolean(),
  /** An on-duty nurse to accompany a home visit (optional; picked from `list_on_duty_nurses`). */
  homeVisitNurseStaffId: idSchema.nullable(),
});
export type VisitFormValues = z.infer<typeof visitFormSchema>;

export const newReceptionVisitInputSchema = visitFormSchema
  .extend({
    patientId: idSchema.nullable(),
    newPatient: createPatientSchema.nullable(),
    /** The desk saw today's open visit and wants another one. */
    allowSecondVisit: z.boolean(),
  })
  .refine((value) => (value.patientId === null) !== (value.newPatient === null), {
    message: "Choose an existing patient or enter a new one",
    path: ["patientId"],
  });
export type NewReceptionVisitInput = z.infer<typeof newReceptionVisitInputSchema>;

export const receptionVisitResultSchema = z.object({
  visit: visitSchema,
  token: visitTokenSchema,
});
export type ReceptionVisitResult = z.infer<typeof receptionVisitResultSchema>;
