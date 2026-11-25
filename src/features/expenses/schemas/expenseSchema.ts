import { z } from "zod";

import {
  idSchema,
  isoDateSchema,
  moneyPaiseSchema,
} from "@/shared/schemas/primitives";

export const EXPENSE_CATEGORIES = [
  "salary",
  "utilities",
  "supplies",
  "maintenance",
  "other",
] as const;

export const expenseSchema = z.object({
  id: idSchema,
  shiftId: idSchema.nullable(),
  category: z.enum(EXPENSE_CATEGORIES),
  description: z.string().min(1).max(200),
  amountPaise: moneyPaiseSchema,
  spentOn: isoDateSchema,
  createdAt: z.string(),
});

export type Expense = z.infer<typeof expenseSchema>;

export const createExpenseSchema = expenseSchema.omit({
  id: true,
  createdAt: true,
});

export type CreateExpenseInput = z.infer<typeof createExpenseSchema>;
