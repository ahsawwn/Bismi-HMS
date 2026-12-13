import { z } from "zod";

import { apiCall } from "@/shared/lib/api";
import {
  expensePersonSchema,
  expenseSchema,
  type CreateExpenseInput,
  type ExpensePerson,
  type Expense,
} from "../schemas/expenseSchema";

export function listExpenses(): Promise<Expense[]> {
  return apiCall("GET", "/list_expenses", undefined, z.array(expenseSchema));
}

export function listExpensePeople(): Promise<ExpensePerson[]> {
  return apiCall("GET", "/list_expense_people", undefined, z.array(expensePersonSchema));
}

export function createExpense(input: CreateExpenseInput): Promise<Expense> {
  return apiCall("POST", "/create_expense", { input }, expenseSchema);
}

export function deleteExpense(id: Expense["id"]): Promise<boolean> {
  return apiCall("POST", "/delete_expense", { id }, z.boolean());
}
