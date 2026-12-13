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

/** What an expense paid to or for a person was (Rust `attribution::EXPENSE_KINDS`). */
export const EXPENSE_KINDS = [
  "general",
  "salary_advance",
  "reimbursement",
  "bonus",
  "penalty",
  "loan",
  "training",
  "other",
] as const;
export type ExpenseKind = (typeof EXPENSE_KINDS)[number];

export function expenseKindLabel(kind: string): string {
  const words = kind.replace(/_/g, " ");
  return words.charAt(0).toUpperCase() + words.slice(1);
}

export const expenseSchema = z.object({
  id: idSchema,
  shiftId: idSchema.nullable(),
  category: z.enum(EXPENSE_CATEGORIES),
  description: z.string().min(1).max(200),
  amountPaise: moneyPaiseSchema,
  spentOn: isoDateSchema,
  createdAt: z.string(),
  attributedToType: z.enum(["staff", "doctor"]).nullable(),
  attributedToId: idSchema.nullable(),
  attributedToName: z.string().nullable(),
  expenseKind: z.enum(EXPENSE_KINDS),
});

export type Expense = z.infer<typeof expenseSchema>;

export const createExpenseSchema = expenseSchema
  .omit({ id: true, createdAt: true, attributedToName: true })
  .refine((value) => value.attributedToType === null || value.attributedToId !== null, {
    path: ["attributedToId"],
    message: "Choose who this expense is for",
  });

export const expensePersonSchema = z.object({
  kind: z.enum(["staff", "doctor"]),
  id: idSchema,
  name: z.string(),
});
export type ExpensePerson = z.infer<typeof expensePersonSchema>;

export type CreateExpenseInput = z.infer<typeof createExpenseSchema>;
