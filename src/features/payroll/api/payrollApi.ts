import { z } from "zod";

import { invokeCommand } from "@/shared/lib/tauri";
import {
  salaryPaymentSchema,
  type CreateSalaryPaymentInput,
  type SalaryPayment,
} from "../schemas/payrollSchema";

export async function listPayroll(month: string): Promise<SalaryPayment[]> {
  const result = await invokeCommand<unknown>("list_payroll", { month });
  if (!result.ok) throw new Error(result.error.message);
  return z.array(salaryPaymentSchema).parse(result.data);
}

export async function createSalaryPayment(
  input: CreateSalaryPaymentInput
): Promise<SalaryPayment> {
  const result = await invokeCommand<unknown>("create_salary_payment", { input });
  if (!result.ok) throw new Error(result.error.message);
  return salaryPaymentSchema.parse(result.data);
}

export async function deleteSalaryPayment(id: number): Promise<boolean> {
  const result = await invokeCommand<unknown>("delete_salary_payment", { id });
  if (!result.ok) throw new Error(result.error.message);
  return z.boolean().parse(result.data);
}
