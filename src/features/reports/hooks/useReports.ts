import { useMutation } from "@tanstack/react-query";
import { toast } from "sonner";

import { generateInvoicePdf } from "@/features/invoices/api/invoiceApi";
import { generateNightReport } from "@/features/pharmacy/night/api/nightApi";
import { renderPdf, type PdfData } from "@/shared/lib/pdf";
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
import { generateShiftHistoryPath } from "../api/shiftHistoryReportApi";

/** Reports without a pdfme template keep the Rust path and named web route. */
function useRustReportMutation<TArgs>(label: string, generate: (args: TArgs) => Promise<string>) {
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

/** Templated reports render through renderPdf; Rust stays the default engine. */
function useTemplateReportMutation<TArgs>(
  label: string,
  kind: string,
  generate: (args: TArgs) => Promise<string>,
  data: (args: TArgs) => PdfData,
) {
  return useMutation({
    mutationFn: async (args: TArgs) => {
      await renderPdf(kind, data(args), () => generate(args));
      return kind;
    },
    onSuccess: () => toast.success(`${label} opened`),
    onError: (error) => toast.error(error.message),
  });
}

export function useGenerateShiftReport() {
  return useTemplateReportMutation(
    "Shift report",
    "shift_closing_a4",
    generateShiftReport,
    (shiftId) => ({ shiftId }),
  );
}

export function useGenerateInvoiceReport() {
  return useTemplateReportMutation(
    "Invoice",
    "invoice_a4",
    generateInvoicePdf,
    (visitId) => ({ visitId }),
  );
}

export function useGenerateDailyReport() {
  return useRustReportMutation("Daily report", generateDailyReport);
}

export function useGenerateDayBookReport() {
  return useTemplateReportMutation(
    "Day Book",
    "day_book_a4",
    generateDayBookReport,
    (date) => ({ date }),
  );
}

export function useGenerateMonthlyReport() {
  return useRustReportMutation("Monthly report", generateMonthlyReport);
}

export function useGeneratePayslipReport() {
  return useTemplateReportMutation(
    "Payslip",
    "payroll_slip_a4",
    generatePayslipReport,
    (input) => ({ input }),
  );
}

export function useGeneratePayrollSummaryReport() {
  return useTemplateReportMutation(
    "Payroll summary",
    "payroll_summary_a4",
    generatePayrollSummaryReport,
    (month) => ({ month }),
  );
}

export function useGenerateDoctorReport() {
  return useRustReportMutation("Doctor performance report", generateDoctorPerformanceReport);
}

export function useGenerateExpenseReport() {
  return useRustReportMutation("Expense report", generateExpenseReport);
}

export function useGenerateShiftHistoryReport() {
  return useRustReportMutation("Shift history", (range: DateRangeInput) =>
    generateShiftHistoryPath({ from: range.startDate, to: range.endDate }),
  );
}

export function usePrintVisitPacket() {
  return useMutation({
    mutationFn: printVisitPacket,
    onSuccess: () => toast.success("Print packet opened"),
    onError: (error) => toast.error(error.message),
  });
}

export type { DateRangeInput };

export function useGenerateNightReport() {
  return useRustReportMutation<DateRangeInput>("Night pharmacy report", generateNightReport);
}
