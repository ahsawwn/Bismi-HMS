import { z } from "zod";

import {
  idSchema,
  isoDateSchema,
  moneyPaiseSchema,
  phoneSchema,
} from "@/shared/schemas/primitives";

export const GENDERS = ["male", "female", "other"] as const;
export const BLOOD_GROUPS = ["A+", "A-", "B+", "B-", "O+", "O-", "AB+", "AB-"] as const;
export const WALK_IN_REASON = "No CNIC available (walk-in)";

export const cnicSchema = z
  .string()
  .regex(/^\d{5}-\d{7}-\d$/, "CNIC must be 12345-1234567-1");

export const patientSchema = z.object({
  id: idSchema,
  name: z.string().min(1).max(100),
  phone: phoneSchema.nullable(),
  altPhone: phoneSchema.nullable(),
  cnic: cnicSchema.nullable(),
  cnicReason: z.string().max(200).nullable(),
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
  importedAt: z.string().nullable(),
});

export const patientSummarySchema = z.object({
  patient: patientSchema,
  lastVisitAt: z.string().nullable(),
  visitCount: z.number().int().nonnegative(),
  totalBilledPaise: moneyPaiseSchema,
});

export const patientFieldsSchema = patientSchema.omit({
  id: true,
  createdAt: true,
  updatedAt: true,
  importedAt: true,
});
export type PatientFields = z.infer<typeof patientFieldsSchema>;

/** `allowSharedPhone` is the answer "No, different person" to a shared phone. */
export const createPatientSchema = patientFieldsSchema
  .extend({ allowSharedPhone: z.boolean().optional() })
  .superRefine((value, context) => {
  if (!value.cnic && !value.cnicReason) {
    context.addIssue({
      code: "custom",
      path: ["cnic"],
      message: "Enter a CNIC or select \"No CNIC available (walk-in)\" and give a reason",
    });
  }
});

/** Legacy patients may keep a null CNIC, so updates do not require one. */
export const updatePatientSchema = patientFieldsSchema.extend({
  allowSharedPhone: z.boolean().optional(),
  /** Admin only, and only when an existing CNIC changes. */
  cnicChangeReason: z.string().max(300).nullable().optional(),
});

export type Patient = z.infer<typeof patientSchema>;
export type PatientSummary = z.infer<typeof patientSummarySchema>;
export type CreatePatientInput = z.infer<typeof createPatientSchema>;
export type UpdatePatientInput = z.infer<typeof updatePatientSchema>;
