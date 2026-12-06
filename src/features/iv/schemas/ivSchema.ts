import { z } from "zod";

import { idSchema } from "@/shared/schemas/primitives";

export const ivRecordingSchema = z.object({
  id: idSchema,
  visitId: idSchema,
  patientId: idSchema.nullable(),
  patientName: z.string(),
  doctorId: idSchema,
  doctorName: z.string(),
  medicineName: z.string(),
  dosage: z.string().nullable(),
  frequency: z.string().nullable(),
  reason: z.string().nullable(),
  admissionId: idSchema.nullable(),
  createdBy: z.string(),
  createdAt: z.string(),
  /** Set by the ward nurse on the phone: ordered → running → completed. */
  status: z.enum(["ordered", "running", "completed", "cancelled"]),
  statusUpdatedAt: z.string().nullable(),
  statusUpdatedBy: z.string().nullable(),
});
export type IvRecording = z.infer<typeof ivRecordingSchema>;

export const createIvRecordingSchema = z.object({
  visitId: idSchema,
  medicineName: z.string().trim().min(1, "Medicine name is required").max(120),
  dosage: z.string().trim().max(80).nullable(),
  frequency: z.string().trim().max(80).nullable(),
  reason: z.string().trim().max(300).nullable(),
});
export type CreateIvRecordingInput = z.infer<typeof createIvRecordingSchema>;

export const convertIvToIpdSchema = z.object({
  visitId: idSchema,
  bedId: idSchema,
  notes: z.string().trim().max(300).nullable(),
});
export type ConvertIvToIpdInput = z.infer<typeof convertIvToIpdSchema>;
