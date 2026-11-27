import { useMutation } from "@tanstack/react-query";
import { toast } from "sonner";

import { generateInvoicePdf } from "@/features/invoices/api/invoiceApi";
import {
  generateDailyReport,
  generateDayBookReport,
  generateDoctorPerformanceReport,
  generateExpenseReport,
  generateMonthlyReport,
  generatePayslipReport,
  generatePayrollSummaryReport,
  generateShiftReport,
  openReport,
  printVisitPacket,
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

export function useGenerateInvoiceReport() {
  return useReportMutation("Invoice", generateInvoicePdf);
}

export function useGenerateDailyReport() {
  return useReportMutation("Daily report", generateDailyReport);
}

export function useGenerateDayBookReport() {
  return useReportMutation("Day Book", generateDayBookReport);
}

export function useGenerateMonthlyReport() {
  return useReportMutation("Monthly report", generateMonthlyReport);
}

export function useGeneratePayslipReport() {
  return useReportMutation("Payslip", generatePayslipReport);
}

export function useGeneratePayrollSummaryReport() {
  return useReportMutation("Payroll summary", generatePayrollSummaryReport);
}

export function useGenerateDoctorReport() {
  return useReportMutation("Doctor performance report", generateDoctorPerformanceReport);
}

export function useGenerateExpenseReport() {
  return useReportMutation("Expense report", generateExpenseReport);
}

export function usePrintVisitPacket() {
  return useMutation({
    mutationFn: printVisitPacket,
    onSuccess: () => toast.success("Print packet opened"),
    onError: (error) => toast.error(error.message),
  });
}

export type { DateRangeInput };
