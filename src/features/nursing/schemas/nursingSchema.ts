import { z } from "zod";

import { idSchema } from "@/shared/schemas/primitives";

/** One vitals reading. Timestamps are UTC `YYYY-MM-DD HH:MM:SS`. */
export const vitalsSchema = z.object({
  id: idSchema,
  admissionId: idSchema,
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
  painScore: z.number().int().nullable(),
  notes: z.string().nullable(),
});
export type Vitals = z.infer<typeof vitalsSchema>;

/** Append-only nursing note (nurse or doctor). */
export const admissionNoteSchema = z.object({
  id: idSchema,
  admissionId: idSchema,
  note: z.string(),
  createdAt: z.string(),
  createdBy: idSchema,
  createdByName: z.string(),
  createdByRole: z.string(),
});
export type AdmissionNote = z.infer<typeof admissionNoteSchema>;

/** An active nurse, for reception's home-visit nurse picker. No money. */
export const nurseOptionSchema = z.object({
  userId: idSchema,
  staffId: idSchema.nullable(),
  name: z.string(),
});
export type NurseOption = z.infer<typeof nurseOptionSchema>;

/** SQLite `datetime('now')` text is UTC without a zone marker. */
export function parseUtc(value: string): Date {
  return new Date(`${value.replace(" ", "T")}Z`);
}
