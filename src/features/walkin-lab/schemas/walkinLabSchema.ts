import { z } from "zod";

import { createPatientSchema } from "@/features/patients/schemas/patientSchema";
import { paymentMethodSchema } from "@/features/payments/lib/methods";
import { idSchema, moneyPaiseSchema } from "@/shared/schemas/primitives";

export const walkinPaymentSchema = z.object({
  amountPaise: moneyPaiseSchema,
  method: paymentMethodSchema,
  reference: z.string().max(100).nullable(),
});
export type WalkinPayment = z.infer<typeof walkinPaymentSchema>;

export const createWalkinLabSchema = z
  .object({
    patientId: idSchema.nullable(),
    newPatient: createPatientSchema.nullable(),
    allowSecondVisit: z.boolean(),
    testIds: z.array(idSchema),
    profileIds: z.array(idSchema),
    /** null = pay later at the desk; the slip then shows the balance. */
    payment: walkinPaymentSchema.nullable(),
  })
  .refine((value) => (value.patientId === null) !== (value.newPatient === null), {
    message: "Choose an existing patient or enter a new one",
    path: ["patientId"],
  })
  .refine((value) => value.testIds.length + value.profileIds.length > 0, {
    message: "Select at least one lab test",
    path: ["testIds"],
  });
export type CreateWalkinLabInput = z.infer<typeof createWalkinLabSchema>;

export const walkinLabResultSchema = z.object({
  visitId: idSchema,
  patientId: idSchema,
  patientName: z.string(),
  labOrderId: idSchema,
  reportingAt: z.string(),
  reportingTime: z.string(),
  totalPaise: moneyPaiseSchema,
  paidPaise: moneyPaiseSchema,
  balancePaise: moneyPaiseSchema,
});
export type WalkinLabResult = z.infer<typeof walkinLabResultSchema>;

export const walkinReceiptSchema = z.object({
  visitId: idSchema,
  hospitalName: z.string(),
  hospitalPhone: z.string().nullable(),
  date: z.string(),
  time: z.string(),
  patientName: z.string(),
  cnic: z.string().nullable(),
  phone: z.string().nullable(),
  items: z.array(z.object({ description: z.string(), amountPaise: moneyPaiseSchema })),
  totalPaise: moneyPaiseSchema,
  paidPaise: moneyPaiseSchema,
  balancePaise: moneyPaiseSchema,
  paymentMethod: z.string().nullable(),
  reportingAt: z.string(),
  reportingTime: z.string(),
});
export type WalkinReceipt = z.infer<typeof walkinReceiptSchema>;

const hours = z.number().int().min(1).max(720);
export const turnaroundSettingsSchema = z.object({
  hematologyHours: hours,
  biochemistryHours: hours,
  serologyHours: hours,
  microbiologyHours: hours,
  pathologyHours: hours,
  urineHours: hours,
  defaultHours: hours,
  bufferPercent: z.number().int().min(0).max(100),
});
export type TurnaroundSettings = z.infer<typeof turnaroundSettingsSchema>;
