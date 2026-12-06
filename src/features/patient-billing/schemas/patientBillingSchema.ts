import { z } from "zod";

import { paymentRowSchema } from "@/features/payments/schemas/paymentSchema";
import { paymentMethodSchema } from "@/features/payments/lib/methods";
import { visitChargeSchema } from "@/features/visits/schemas/visitSchema";
import {
  idSchema, isoDateSchema, moneyPaiseSchema, signedMoneyPaiseSchema,
} from "@/shared/schemas/primitives";

export const billingSummarySchema = z.object({
  patientId: idSchema,
  totalBilledPaise: moneyPaiseSchema,
  totalPaidPaise: signedMoneyPaiseSchema,
  outstandingPaise: signedMoneyPaiseSchema,
  oldestUnpaidDate: isoDateSchema.nullable(),
  unpaidChargeCount: z.number().int().nonnegative(),
});
export type BillingSummary = z.infer<typeof billingSummarySchema>;

/** A charge on a cancelled visit comes back as `voided`. */
export const billingChargeSchema = visitChargeSchema.extend({
  voidedAt: z.string().nullable(),
  voidedReason: z.string().nullable(),
  businessDate: isoDateSchema,
  visitStatus: z.string(),
  invoiceNumber: z.string().nullable(),
  doctorName: z.string().nullable(),
});
export type BillingCharge = z.infer<typeof billingChargeSchema>;

export const billingStatusFilterSchema = z.enum(["all", "unpaid", "partial", "paid"]);
export type BillingStatusFilter = z.infer<typeof billingStatusFilterSchema>;

export const chargeFilterSchema = z.object({
  status: billingStatusFilterSchema,
  from: isoDateSchema.nullable(),
  to: isoDateSchema.nullable(),
  includeVoided: z.boolean(),
});
export type ChargeFilter = z.infer<typeof chargeFilterSchema>;

export const bulkCollectSchema = z.object({
  patientId: idSchema,
  charges: z.array(z.object({ chargeId: idSchema, amountPaise: moneyPaiseSchema.positive() })).min(1),
  splits: z
    .array(z.object({
      method: paymentMethodSchema,
      amountPaise: moneyPaiseSchema.positive(),
      reference: z.string().max(100).nullable(),
    }))
    .min(1),
  notes: z.string().max(300).nullable(),
});
export type BulkCollectInput = z.infer<typeof bulkCollectSchema>;

export const bulkCollectResultSchema = z.object({
  paymentIds: z.array(idSchema),
  collectedPaise: moneyPaiseSchema,
  summary: billingSummarySchema,
});

export const outstandingPatientSchema = z.object({
  patientId: idSchema,
  name: z.string(),
  phone: z.string().nullable(),
  outstandingPaise: moneyPaiseSchema,
  oldestUnpaidDate: isoDateSchema,
  chargeCount: z.number().int().positive(),
});
export type OutstandingPatient = z.infer<typeof outstandingPatientSchema>;

export const patientPaymentsSchema = z.array(paymentRowSchema);
