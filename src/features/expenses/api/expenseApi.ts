import { z } from "zod";

import { apiCall } from "@/shared/lib/api";
import {
  expenseSchema,
  type CreateExpenseInput,
  type Expense,
} from "../schemas/expenseSchema";

export function listExpenses(): Promise<Expense[]> {
  return apiCall("GET", "/list_expenses", undefined, z.array(expenseSchema));
}

export function createExpense(input: CreateExpenseInput): Promise<Expense> {
  return apiCall("POST", "/create_expense", { input }, expenseSchema);
}

export function deleteExpense(id: Expense["id"]): Promise<boolean> {
  return apiCall("POST", "/delete_expense", { id }, z.boolean());
}
