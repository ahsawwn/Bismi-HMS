import { z } from "zod";

import { idSchema, moneyPaiseSchema } from "@/shared/schemas/primitives";

export const wardTypeSchema = z.enum([
  "general",
  "private",
  "semi_private",
  "icu",
  "emergency",
  "maternity",
  "pediatric",
]);
export type WardType = z.infer<typeof wardTypeSchema>;

export const bedStatusSchema = z.enum(["available", "occupied", "maintenance"]);
export type BedStatus = z.infer<typeof bedStatusSchema>;

export const admissionStatusSchema = z.enum(["admitted", "discharged", "transferred"]);
export type AdmissionStatus = z.infer<typeof admissionStatusSchema>;

const nullableText = (max: number) => z.string().max(max).nullable();

export const wardSchema = z.object({
  id: idSchema,
  name: z.string(),
  wardType: wardTypeSchema,
  floor: z.string().nullable(),
  notes: z.string().nullable(),
  active: z.boolean(),
  createdAt: z.string(),
});
export type Ward = z.infer<typeof wardSchema>;

export const createWardSchema = z.object({
  name: z.string().trim().min(1).max(80),
  wardType: wardTypeSchema,
  floor: nullableText(40),
  notes: nullableText(500),
});
export type CreateWardInput = z.infer<typeof createWardSchema>;

export const updateWardSchema = createWardSchema.extend({ active: z.boolean() });
export type UpdateWardInput = z.infer<typeof updateWardSchema>;

export const bedSchema = z.object({
  id: idSchema,
  wardId: idSchema,
  wardName: z.string(),
  bedNumber: z.string(),
  status: bedStatusSchema,
  /** Absent for doctor reads, which must never receive billing amounts. */
  dailyRatePaise: moneyPaiseSchema.optional(),
  notes: z.string().nullable(),
});
export type Bed = z.infer<typeof bedSchema>;

export const createBedSchema = z.object({
  wardId: idSchema,
  bedNumber: z.string().trim().min(1).max(32),
  dailyRatePaise: moneyPaiseSchema,
  notes: nullableText(500),
});
export type CreateBedInput = z.infer<typeof createBedSchema>;

export const updateBedSchema = z.object({
  wardId: idSchema,
  bedNumber: z.string().trim().min(1).max(32),
  status: bedStatusSchema,
  dailyRatePaise: moneyPaiseSchema,
  notes: nullableText(500),
});
export type UpdateBedInput = z.infer<typeof updateBedSchema>;

export const admissionSchema = z.object({
  id: idSchema,
  patientId: idSchema,
  patientName: z.string(),
  bedId: idSchema,
  bedNumber: z.string(),
  wardName: z.string(),
  doctorId: idSchema.nullable(),
  doctorName: z.string().nullable(),
  visitId: idSchema.nullable(),
  admittedOn: z.string(),
  dischargedOn: z.string().nullable(),
  status: admissionStatusSchema,
  /** Absent for doctor reads, which must never receive billing amounts. */
  dailyRatePaise: moneyPaiseSchema.optional(),
  notes: z.string().nullable(),
  createdAt: z.string(),
});
export type Admission = z.infer<typeof admissionSchema>;

export const createAdmissionSchema = z.object({
  patientId: idSchema,
  bedId: idSchema,
  doctorId: idSchema.nullable(),
  visitId: idSchema.nullable(),
  dailyRatePaise: moneyPaiseSchema.nullable(),
  notes: nullableText(500),
});
export type CreateAdmissionInput = z.infer<typeof createAdmissionSchema>;

export const dischargeAdmissionSchema = z.object({ notes: nullableText(500) });
export type DischargeAdmissionInput = z.infer<typeof dischargeAdmissionSchema>;

export const transferAdmissionSchema = z.object({
  toBedId: idSchema,
  reason: z.string().trim().min(1).max(200),
});
export type TransferAdmissionInput = z.infer<typeof transferAdmissionSchema>;

export const bedTransferSchema = z.object({
  id: idSchema,
  admissionId: idSchema,
  patientName: z.string(),
  fromBedId: idSchema,
  fromBedNumber: z.string(),
  toBedId: idSchema,
  toBedNumber: z.string(),
  transferredAt: z.string(),
  reason: z.string().nullable(),
  performedBy: z.string().nullable(),
});
export type BedTransfer = z.infer<typeof bedTransferSchema>;

export const ipdSummarySchema = z.object({
  activeAdmissions: z.number().int().nonnegative(),
  availableBeds: z.number().int().nonnegative(),
  occupiedBeds: z.number().int().nonnegative(),
  maintenanceBeds: z.number().int().nonnegative(),
});
export type IpdSummary = z.infer<typeof ipdSummarySchema>;
