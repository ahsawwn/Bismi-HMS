import { z } from "zod";

import {
  idSchema,
  isoDateSchema,
  quantitySchema,
} from "@/shared/schemas/primitives";

export const prescriptionItemSchema = z.object({
  id: idSchema,
  prescriptionId: idSchema,
  medicineName: z.string().min(1).max(200),
  dosage: z.string().max(100).nullable(),
  frequency: z.string().max(100).nullable(),
  durationDays: quantitySchema.nullable(),
  instructions: z.string().max(300).nullable(),
  sortOrder: z.number().int().nonnegative(),
  /** Catalogue drug the name was picked from (details copied at save). */
  drugId: idSchema.nullable().optional(),
  genericName: z.string().nullable().optional(),
});

export const prescriptionSchema = z.object({
  id: idSchema,
  visitId: idSchema,
  doctorId: idSchema.nullable(),
  doctorName: z.string().nullable(),
  complaints: z.string().max(1000).nullable(),
  diagnosis: z.string().max(1000).nullable(),
  advice: z.string().max(1000).nullable(),
  followUpOn: isoDateSchema.nullable(),
  createdAt: z.string(),
  items: z.array(prescriptionItemSchema),
});

export type Prescription = z.infer<typeof prescriptionSchema>;
export type PrescriptionItem = z.infer<typeof prescriptionItemSchema>;

const prescriptionItemInputSchema = z.object({
  medicineName: z.string().min(1).max(200),
  dosage: z.string().max(100).nullable(),
  frequency: z.string().max(100).nullable(),
  durationDays: quantitySchema.nullable(),
  instructions: z.string().max(300).nullable(),
  drugId: idSchema.nullable().optional(),
});

export const createPrescriptionSchema = z.object({
  visitId: idSchema,
  doctorId: idSchema.nullable(),
  complaints: z.string().max(1000).nullable(),
  diagnosis: z.string().max(1000).nullable(),
  advice: z.string().max(1000).nullable(),
  followUpOn: isoDateSchema.nullable(),
  items: z.array(prescriptionItemInputSchema).max(100),
});

export const updatePrescriptionSchema = createPrescriptionSchema.omit({ visitId: true });

export type PrescriptionItemInput = z.infer<typeof prescriptionItemInputSchema>;
export type CreatePrescriptionInput = z.infer<typeof createPrescriptionSchema>;
export type UpdatePrescriptionInput = z.infer<typeof updatePrescriptionSchema>;
