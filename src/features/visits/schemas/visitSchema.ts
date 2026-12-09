import { z } from "zod";

import { paymentMethodSchema } from "@/features/payments/lib/methods";
import { chargeStatusSchema } from "@/features/payments/schemas/paymentSchema";
import { idSchema, moneyPaiseSchema, signedMoneyPaiseSchema } from "@/shared/schemas/primitives";

export const visitStatusSchema = z.enum(["open", "completed", "cancelled"]);
export const genderSchema = z.enum(["male", "female", "other"]);
/** Surgery categories are added by the OT module only (AddChargeDialog keeps the first four). */
export const chargeCategorySchema = z.enum([
  "doctor_fee", "lab", "pharmacy", "other", "surgery", "ot_charges", "anesthesia",
]);
/** "Paid now" choice when adding a charge; part payments use the ledger. */
export const paidMethodSchema = z.union([paymentMethodSchema, z.literal("unpaid")]);

export type VisitStatus = z.infer<typeof visitStatusSchema>;
export type ChargeCategory = z.infer<typeof chargeCategorySchema>;
export type PaidMethod = z.infer<typeof paidMethodSchema>;

export const visitChargeSchema = z.object({
  id: idSchema,
  visitId: idSchema,
  category: chargeCategorySchema,
  description: z.string(),
  amountPaise: moneyPaiseSchema,
  createdAt: z.string(),
  // Computed by the server from the payments ledger.
  paidPaise: signedMoneyPaiseSchema,
  balancePaise: signedMoneyPaiseSchema,
  status: chargeStatusSchema,
  methods: z.array(paymentMethodSchema),
});

export type VisitCharge = z.infer<typeof visitChargeSchema>;

export const visitSchema = z.object({
  id: idSchema,
  shiftId: idSchema,
  patientId: idSchema.nullable(),
  patientName: z.string(),
  patientPhone: z.string().nullable(),
  patientAge: z.number().int().nullable(),
  patientGender: genderSchema.nullable(),
  doctorId: idSchema.nullable(),
  doctorName: z.string().nullable(),
  status: visitStatusSchema,
  // Clinical roles receive a redacted payload without any billing fields.
  invoiceNumber: z.string().nullable().optional(),
  invoiceGeneratedAt: z.string().nullable().optional(),
  notes: z.string().nullable(),
  createdAt: z.string(),
  totalPaise: moneyPaiseSchema.optional(),
  patientCnic: z.string().nullable().optional(),
  /** `opd`, `ipd`, `walkin_lab` or `emergency`; absent on the doctor-facing view. */
  visitType: z.string().optional(),
});

export type Visit =z.infer<typeof visitSchema>;

export const visitDetailSchema = visitSchema.extend({
  charges: z.array(visitChargeSchema).optional(),
});

export type VisitDetail = z.infer<typeof visitDetailSchema>;

export const createVisitSchema = z.object({
  shiftId: idSchema,
  patientId: idSchema,
  doctorId: idSchema.nullable(),
  notes: z.string().max(500).nullable(),
});

export type CreateVisitInput = z.infer<typeof createVisitSchema>;

/**
 * The form does not own the shift: the shell resolves the open shift at submit
 * time. Keeping `shiftId` out of the form schema prevents the resolver from
 * rejecting the placeholder value before that override happens.
 */
export const createVisitFormSchema = createVisitSchema.omit({ shiftId: true });

export type CreateVisitFormValues = z.infer<typeof createVisitFormSchema>;

export const setVisitStatusSchema = z.object({ status: visitStatusSchema });
export type SetVisitStatusInput = z.infer<typeof setVisitStatusSchema>;

export const createChargeSchema = z.object({
  visitId: idSchema,
  category: chargeCategorySchema,
  description: z.string().min(1).max(200),
  amountPaise: moneyPaiseSchema,
  paidMethod: paidMethodSchema.nullable(),
  paidReference: z.string().max(100).nullable(),
});

export type CreateChargeInput = z.infer<typeof createChargeSchema>;

export const createChargeFormSchema = createChargeSchema.extend({
  amountRupees: z.number().nonnegative(),
}).omit({ amountPaise: true });

export type CreateChargeFormValues = z.infer<typeof createChargeFormSchema>;
