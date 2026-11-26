import { z } from "zod";

import {
  idSchema,
  isoDateSchema,
  moneyPaiseSchema,
  monthSchema,
} from "@/shared/schemas/primitives";

export const PAYMENT_METHODS = ["cash", "bank", "online"] as const;

export const salaryPaymentSchema = z.object({
  id: idSchema,
  staffId: idSchema,
  staffName: z.string().min(1),
  month: monthSchema,
  amountPaise: moneyPaiseSchema,
  paidOn: isoDateSchema,
  paymentMethod: z.enum(PAYMENT_METHODS),
  notes: z.string().nullable(),
  createdAt: z.string(),
});

export type SalaryPayment = z.infer<typeof salaryPaymentSchema>;

export const createSalaryPaymentSchema = salaryPaymentSchema.omit({
  id: true,
  staffName: true,
  createdAt: true,
});

export type CreateSalaryPaymentInput = z.infer<typeof createSalaryPaymentSchema>;
