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
});

export type Doctor = z.infer<typeof doctorSchema>;

const doctorFields = z.object({
  name: z.string().min(1, "Name is required").max(100),
  specialty: z.string().max(100).nullable(),
  defaultFeePaise: moneyPaiseSchema,
});

export const createDoctorSchema = doctorFields;
export type CreateDoctorInput = z.infer<typeof createDoctorSchema>;

export const updateDoctorSchema = doctorFields.extend({ active: z.boolean() });
export type UpdateDoctorInput = z.infer<typeof updateDoctorSchema>;
