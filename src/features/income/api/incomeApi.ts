import { z } from "zod";

import { apiCall } from "@/shared/lib/api";
import {
  incomeSchema,
  type CreateIncomeInput,
  type Income,
} from "../schemas/incomeSchema";

export function listIncomes(): Promise<Income[]> {
  return apiCall("GET", "/list_incomes", undefined, z.array(incomeSchema));
}

export function createIncome(input: CreateIncomeInput): Promise<Income> {
  return apiCall("POST", "/create_income", { input }, incomeSchema);
}

export function deleteIncome(id: Income["id"]): Promise<boolean> {
  return apiCall("POST", "/delete_income", { id }, z.boolean());
}
