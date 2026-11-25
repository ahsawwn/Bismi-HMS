import { z } from "zod";

import { invokeCommand } from "@/shared/lib/tauri";
import {
  expenseSchema,
  type CreateExpenseInput,
  type Expense,
} from "../schemas/expenseSchema";

export async function listExpenses(): Promise<Expense[]> {
  const result = await invokeCommand<unknown>("list_expenses");
  if (!result.ok) throw new Error(result.error.message);
  return z.array(expenseSchema).parse(result.data);
}

export async function createExpense(input: CreateExpenseInput): Promise<Expense> {
  const result = await invokeCommand<unknown>("create_expense", { input });
  if (!result.ok) throw new Error(result.error.message);
  return expenseSchema.parse(result.data);
}

export async function deleteExpense(id: Expense["id"]): Promise<boolean> {
  const result = await invokeCommand<unknown>("delete_expense", { id });
  if (!result.ok) throw new Error(result.error.message);
  return z.boolean().parse(result.data);
}
