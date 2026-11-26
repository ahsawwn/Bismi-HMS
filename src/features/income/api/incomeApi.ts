import { z } from "zod";

import { invokeCommand } from "@/shared/lib/tauri";
import {
  incomeSchema,
  type CreateIncomeInput,
  type Income,
} from "../schemas/incomeSchema";

export async function listIncomes(): Promise<Income[]> {
  const result = await invokeCommand<unknown>("list_incomes");
  if (!result.ok) throw new Error(result.error.message);
  return z.array(incomeSchema).parse(result.data);
}

export async function createIncome(input: CreateIncomeInput): Promise<Income> {
  const result = await invokeCommand<unknown>("create_income", { input });
  if (!result.ok) throw new Error(result.error.message);
  return incomeSchema.parse(result.data);
}

export async function deleteIncome(id: Income["id"]): Promise<boolean> {
  const result = await invokeCommand<unknown>("delete_income", { id });
  if (!result.ok) throw new Error(result.error.message);
  return z.boolean().parse(result.data);
}
