import { z } from "zod";

import { idSchema, moneyPaiseSchema } from "@/shared/schemas/primitives";

export const doctorSchema = z.object({
  id: idSchema,
  name: z.string().min(1),
  specialty: z.string().nullable(),
  defaultFeePaise: moneyPaiseSchema,
  active: z.boolean(),
  onDuty: z.boolean(),
  createdAt: z.string(),
  pmdcNumber: z.string().nullable(),
  specialtyDetail: z.string().nullable().optional().default(null),
  /** Reception may book home visits with this doctor. */
  homeVisitEnabled: z.boolean().optional().default(false),
  offDutyReason: z.string().nullable().optional().default(null),
  offDutySince: z.string().nullable().optional().default(null),
});

export const availableDoctorSchema = z.object({
  id: idSchema,
  name: z.string().min(1),
  specialty: z.string().nullable(),
  defaultFeePaise: moneyPaiseSchema,
  active: z.boolean(),
  onDuty: z.boolean(),
  availableNow: z.boolean(),
  statusNote: z.string().nullable(),
  homeVisitEnabled: z.boolean(),
});
export type AvailableDoctor = z.infer<typeof availableDoctorSchema>;

export type Doctor = z.infer<typeof doctorSchema>;

const doctorFields = z.object({
  name: z.string().min(1, "Name is required").max(100),
  specialty: z.string().max(100).nullable(),
  /** Sub-category, e.g. "Gynecologist", "Obstetrician", "Both". */
  specialtyDetail: z.string().trim().max(100).nullable(),
  defaultFeePaise: moneyPaiseSchema,
});

export const createDoctorSchema = doctorFields;
export type CreateDoctorInput = z.infer<typeof createDoctorSchema>;

export const updateDoctorSchema = doctorFields.extend({
  active: z.boolean(),
  pmdcNumber: z.string().trim().max(40).nullable(),
});
export type UpdateDoctorInput = z.infer<typeof updateDoctorSchema>;
