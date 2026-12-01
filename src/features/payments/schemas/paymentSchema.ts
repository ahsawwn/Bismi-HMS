import { z } from "zod";

import {
  idSchema, isoDateSchema, moneyPaiseSchema, signedMoneyPaiseSchema,
} from "@/shared/schemas/primitives";
import { paymentMethodSchema } from "../lib/methods";

export const chargeStatusSchema = z.enum(["unpaid", "partial", "paid", "voided"]);
export type ChargeStatus = z.infer<typeof chargeStatusSchema>;

export const paymentSchema = z.object({
  id: idSchema,
  chargeId: idSchema,
  shiftId: idSchema,
  businessDate: isoDateSchema,
  /** Negative for a reversal. */
  amountPaise: signedMoneyPaiseSchema,
  method: paymentMethodSchema,
  reference: z.string().nullable(),
  receivedAt: z.string(),
  receivedBy: idSchema.nullable(),
  receivedByName: z.string().nullable(),
  notes: z.string().nullable(),
  reversalOfPaymentId: idSchema.nullable(),
  reversedAt: z.string().nullable(),
  reversedReason: z.string().nullable(),
});
export type Payment = z.infer<typeof paymentSchema>;

export const paymentRowSchema = paymentSchema.extend({
  visitId: idSchema,
  patientName: z.string(),
  chargeDescription: z.string(),
});
export type PaymentRow = z.infer<typeof paymentRowSchema>;

export const chargeStateSchema = z.object({
  chargeId: idSchema,
  visitId: idSchema,
  amountPaise: moneyPaiseSchema,
  paidPaise: signedMoneyPaiseSchema,
  balancePaise: signedMoneyPaiseSchema,
  status: chargeStatusSchema,
  payments: z.array(paymentSchema),
});

export const methodTotalsSchema = z.record(paymentMethodSchema, signedMoneyPaiseSchema);
export type MethodTotals = z.infer<typeof methodTotalsSchema>;

export const shiftCloseSummarySchema = z.object({
  shiftId: idSchema,
  openingCashPaise: moneyPaiseSchema,
  cashReceivedPaise: signedMoneyPaiseSchema,
  expensesPaise: moneyPaiseSchema,
  expectedCashPaise: signedMoneyPaiseSchema,
  byMethod: methodTotalsSchema,
  total: signedMoneyPaiseSchema,
});
export type ShiftCloseSummary = z.infer<typeof shiftCloseSummarySchema>;

export const recordPaymentSchema = z.object({
  chargeId: idSchema,
  amountPaise: moneyPaiseSchema.positive(),
  method: paymentMethodSchema,
  reference: z.string().max(100).nullable(),
  notes: z.string().max(300).nullable(),
});
export type RecordPaymentInput = z.infer<typeof recordPaymentSchema>;

export const reasonSchema = z.string().trim().min(1, "A reason is required").max(300);

export const voidChargeSchema = z.object({
  reason: reasonSchema,
  refund: z.enum(["same_method", "different_method", "keep"]).nullable(),
  refundMethod: paymentMethodSchema.nullable(),
});
export type VoidChargeInput = z.infer<typeof voidChargeSchema>;

export const paymentFilterSchema = z.object({
  from: isoDateSchema,
  to: isoDateSchema,
  method: paymentMethodSchema.nullable(),
  patient: z.string().max(100).nullable(),
});
export type PaymentFilter = z.infer<typeof paymentFilterSchema>;

export const raastQrSchema = z.object({
  payload: z.string(),
  qrDataUrl: z.string().startsWith("data:image/png;base64,"),
});

export const paymentPreferencesSchema = z.object({
  raastEnabled: z.boolean(),
  jazzcashEnabled: z.boolean(),
  jazzcashNumber: z.string(),
  easypaisaEnabled: z.boolean(),
  easypaisaNumber: z.string(),
  requireReferenceForNonCash: z.boolean(),
});
export type PaymentPreferences = z.infer<typeof paymentPreferencesSchema>;
