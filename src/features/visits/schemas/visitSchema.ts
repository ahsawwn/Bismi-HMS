import { z } from "zod";

import { idSchema, moneyPaiseSchema } from "@/shared/schemas/primitives";

export const visitStatusSchema = z.enum(["open", "completed", "cancelled"]);
export const genderSchema = z.enum(["male", "female", "other"]);
export const chargeCategorySchema = z.enum(["doctor_fee", "lab", "pharmacy", "other"]);
export const paidMethodSchema = z.enum(["cash", "card", "online", "unpaid"]);

export type VisitStatus = z.infer<typeof visitStatusSchema>;
export type ChargeCategory = z.infer<typeof chargeCategorySchema>;
export type PaidMethod = z.infer<typeof paidMethodSchema>;

export const visitChargeSchema = z.object({
  id: idSchema,
  visitId: idSchema,
  category: chargeCategorySchema,
  description: z.string(),
  amountPaise: moneyPaiseSchema,
  paidMethod: paidMethodSchema.nullable(),
  createdAt: z.string(),
});

export type VisitCharge = z.infer<typeof visitChargeSchema>;

export const visitSchema = z.object({
  id: idSchema,
  shiftId: idSchema,
  patientName: z.string(),
  patientPhone: z.string().nullable(),
  patientAge: z.number().int().nullable(),
  patientGender: genderSchema.nullable(),
  doctorId: idSchema.nullable(),
  doctorName: z.string().nullable(),
  status: visitStatusSchema,
  notes: z.string().nullable(),
  createdAt: z.string(),
  totalPaise: moneyPaiseSchema,
});

export type Visit = z.infer<typeof visitSchema>;

export const visitDetailSchema = visitSchema.extend({
  charges: z.array(visitChargeSchema),
});

export type VisitDetail = z.infer<typeof visitDetailSchema>;

export const createVisitSchema = z.object({
  shiftId: idSchema,
  patientName: z.string().min(1).max(100),
  patientPhone: z.string().max(20).nullable(),
  patientAge: z.number().int().min(0).max(120).nullable(),
  patientGender: genderSchema.nullable(),
  doctorId: idSchema.nullable(),
  notes: z.string().max(500).nullable(),
});

export type CreateVisitInput = z.infer<typeof createVisitSchema>;

export const setVisitStatusSchema = z.object({ status: visitStatusSchema });
export type SetVisitStatusInput = z.infer<typeof setVisitStatusSchema>;

export const createChargeSchema = z.object({
  visitId: idSchema,
  category: chargeCategorySchema,
  description: z.string().min(1).max(200),
  amountPaise: moneyPaiseSchema,
  paidMethod: paidMethodSchema.nullable(),
});

export type CreateChargeInput = z.infer<typeof createChargeSchema>;

export const createChargeFormSchema = createChargeSchema.extend({
  amountRupees: z.number().nonnegative(),
}).omit({ amountPaise: true });

export type CreateChargeFormValues = z.infer<typeof createChargeFormSchema>;
