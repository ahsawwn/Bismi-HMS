import { z } from "zod";

import {
  idSchema,
  isoDateSchema,
  moneyPaiseSchema,
  phoneSchema,
} from "@/shared/schemas/primitives";

export const GENDERS = ["male", "female", "other"] as const;
export const BLOOD_GROUPS = ["A+", "A-", "B+", "B-", "O+", "O-", "AB+", "AB-"] as const;

export const patientSchema = z.object({
  id: idSchema,
  name: z.string().min(1).max(100),
  phone: phoneSchema.nullable(),
  altPhone: phoneSchema.nullable(),
  gender: z.enum(GENDERS).nullable(),
  dateOfBirth: isoDateSchema.nullable(),
  ageYears: z.number().int().min(0).max(150).nullable(),
  address: z.string().max(500).nullable(),
  bloodGroup: z.enum(BLOOD_GROUPS).nullable(),
  allergies: z.string().max(500).nullable(),
  chronicConditions: z.string().max(500).nullable(),
  notes: z.string().max(1000).nullable(),
  createdAt: z.string(),
  updatedAt: z.string(),
});

export const patientSummarySchema = z.object({
  patient: patientSchema,
  lastVisitAt: z.string().nullable(),
  visitCount: z.number().int().nonnegative(),
  totalBilledPaise: moneyPaiseSchema,
});

export const createPatientSchema = patientSchema.omit({
  id: true,
  createdAt: true,
  updatedAt: true,
});

export const updatePatientSchema = createPatientSchema;

export type Patient = z.infer<typeof patientSchema>;
export type PatientSummary = z.infer<typeof patientSummarySchema>;
export type CreatePatientInput = z.infer<typeof createPatientSchema>;
export type UpdatePatientInput = z.infer<typeof updatePatientSchema>;
