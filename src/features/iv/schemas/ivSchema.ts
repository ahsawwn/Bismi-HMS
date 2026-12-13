import { z } from "zod";

import { idSchema } from "@/shared/schemas/primitives";

export const ivRecordingAdditiveSchema = z.object({
  id: idSchema,
  additiveId: idSchema.nullable(),
  name: z.string(),
  dose: z.string().nullable(),
});
export type IvRecordingAdditive = z.infer<typeof ivRecordingAdditiveSchema>;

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
  fluidId: idSchema.nullable(),
  volumeMl: z.number().int().nullable(),
  rateMlHr: z.number().int().nullable(),
  startedAt: z.string().nullable(),
  pausedAt: z.string().nullable(),
  pauseReason: z.string().nullable(),
  completedAt: z.string().nullable(),
  additives: z.array(ivRecordingAdditiveSchema),
});
export type IvRecording = z.infer<typeof ivRecordingSchema>;

/** One ward's or doctor's active IV, with enough bed context for the mobile
 * lists. Never carries a price — see `ivFluidSchema`/`ivAdditiveSchema` for
 * pricing, which only the catalog (not a patient-level read) carries. */
export const wardIvOrderSchema = ivRecordingSchema.extend({
  wardId: idSchema,
  wardName: z.string(),
  bedLabel: z.string(),
});
export type WardIvOrder = z.infer<typeof wardIvOrderSchema>;

export const ivNoteSchema = z.object({
  id: idSchema,
  ivRecordingId: idSchema,
  note: z.string(),
  createdAt: z.string(),
  createdByName: z.string(),
});
export type IvNote = z.infer<typeof ivNoteSchema>;

/** Catalog pricing is shown only on this ordering screen, never on a
 * patient-level IV read. */
export const ivFluidSchema = z.object({
  id: idSchema,
  name: z.string(),
  shortName: z.string(),
  defaultVolumeMl: z.number().int().nullable(),
  defaultRateMlHr: z.number().int().nullable(),
  pricePaise: z.number().int(),
  commonAdditiveIds: z.array(z.number().int()),
  active: z.boolean(),
});
export type IvFluid = z.infer<typeof ivFluidSchema>;

export const ivAdditiveSchema = z.object({
  id: idSchema,
  name: z.string(),
  shortName: z.string(),
  defaultDose: z.string().nullable(),
  pricePaise: z.number().int(),
  active: z.boolean(),
});
export type IvAdditive = z.infer<typeof ivAdditiveSchema>;

export const ivAdditiveInputSchema = z.object({
  additiveId: idSchema.nullable(),
  name: z.string().trim().min(1).max(120),
  dose: z.string().trim().max(80).nullable(),
});
export type IvAdditiveInput = z.infer<typeof ivAdditiveInputSchema>;

export const createIvRecordingSchema = z.object({
  visitId: idSchema,
  medicineName: z.string().trim().min(1, "Medicine name is required").max(120),
  dosage: z.string().trim().max(80).nullable(),
  frequency: z.string().trim().max(80).nullable(),
  reason: z.string().trim().max(300).nullable(),
  fluidId: idSchema.nullable(),
  volumeMl: z.number().int().positive().nullable(),
  rateMlHr: z.number().int().positive().nullable(),
  additives: z.array(ivAdditiveInputSchema),
});
export type CreateIvRecordingInput = z.infer<typeof createIvRecordingSchema>;

export const convertIvToIpdSchema = z.object({
  visitId: idSchema,
  bedId: idSchema,
  notes: z.string().trim().max(300).nullable(),
});
export type ConvertIvToIpdInput = z.infer<typeof convertIvToIpdSchema>;
