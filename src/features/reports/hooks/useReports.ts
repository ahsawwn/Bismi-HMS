import { useMutation } from "@tanstack/react-query";
import { toast } from "sonner";

import {
  generateDailyReport,
  generateDoctorPerformanceReport,
  generateExpenseReport,
  generateMonthlyReport,
  generateShiftReport,
  openReport,
} from "../api/reportApi";
import type { DateRangeInput } from "../schemas/reportSchema";

function useReportMutation<TArgs>(label: string, generate: (args: TArgs) => Promise<string>) {
  return useMutation({
    mutationFn: async (args: TArgs) => {
      const path = await generate(args);
      await openReport(path);
      return path;
    },
    onSuccess: (path) => toast.success(`${label} opened`, { description: path }),
    onError: (error) => toast.error(error.message),
  });
}

export function useGenerateShiftReport() {
  return useReportMutation("Shift report", generateShiftReport);
}

export function useGenerateDailyReport() {
  return useReportMutation("Daily report", generateDailyReport);
}

export function useGenerateMonthlyReport() {
  return useReportMutation("Monthly report", generateMonthlyReport);
}

export function useGenerateDoctorReport() {
  return useReportMutation("Doctor performance report", generateDoctorPerformanceReport);
}

export function useGenerateExpenseReport() {
  return useReportMutation("Expense report", generateExpenseReport);
}

export type { DateRangeInput };
