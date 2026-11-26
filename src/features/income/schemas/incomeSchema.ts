import { z } from "zod";

import {
  idSchema,
  isoDateSchema,
  moneyPaiseSchema,
} from "@/shared/schemas/primitives";

export const INCOME_PAYMENT_METHODS = ["cash", "bank", "online"] as const;

export const INCOME_SOURCES = [
  "donation",
  "grant",
  "canteen",
  "gift shop",
  "bank interest",
  "other",
] as const;

export const incomeSchema = z.object({
  id: idSchema,
  source: z.string().min(1).max(100),
  description: z.string().min(1).max(200),
  amountPaise: moneyPaiseSchema,
  paymentMethod: z.enum(INCOME_PAYMENT_METHODS),
  receivedOn: isoDateSchema,
  createdAt: z.string(),
});

export type Income = z.infer<typeof incomeSchema>;

export const createIncomeSchema = incomeSchema.omit({ id: true, createdAt: true });

export type CreateIncomeInput = z.infer<typeof createIncomeSchema>;
