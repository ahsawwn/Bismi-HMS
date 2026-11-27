import { z } from "zod";

import { apiCall } from "@/shared/lib/api";
import {
  salaryPaymentSchema,
  type CreateSalaryPaymentInput,
  type SalaryPayment,
} from "../schemas/payrollSchema";

export function listPayroll(month: string): Promise<SalaryPayment[]> {
  return apiCall("GET", "/list_payroll", { month }, z.array(salaryPaymentSchema));
}

export function createSalaryPayment(
  input: CreateSalaryPaymentInput,
): Promise<SalaryPayment> {
  return apiCall("POST", "/create_salary_payment", { input }, salaryPaymentSchema);
}

export function deleteSalaryPayment(id: number): Promise<boolean> {
  return apiCall("POST", "/delete_salary_payment", { id }, z.boolean());
}
