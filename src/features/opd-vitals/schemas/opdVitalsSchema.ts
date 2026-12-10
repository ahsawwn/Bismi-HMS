import { z } from "zod";

import { idSchema } from "@/shared/schemas/primitives";

/** `get_visit_vitals`: one OPD reading on a visit. Stamps are UTC `YYYY-MM-DD HH:MM:SS`. */
export const visitVitalsSchema = z.object({
  id: idSchema,
  visitId: idSchema,
  recordedAt: z.string(),
  recordedBy: idSchema,
  recordedByName: z.string(),
  temperatureC: z.number().nullable(),
  pulseBpm: z.number().int().nullable(),
  bpSystolic: z.number().int().nullable(),
  bpDiastolic: z.number().int().nullable(),
  spo2: z.number().int().nullable(),
  respiratoryRate: z.number().int().nullable(),
  bloodSugarMgdl: z.number().int().nullable(),
  weightKg: z.number().nullable(),
  heightCm: z.number().nullable(),
  painScore: z.number().int().nullable(),
  notes: z.string().nullable(),
});
export type VisitVitals = z.infer<typeof visitVitalsSchema>;
