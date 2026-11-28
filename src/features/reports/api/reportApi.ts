import { openPath } from "@tauri-apps/plugin-opener";

import { apiCall, apiDownload } from "@/shared/lib/api";
import { idSchema } from "@/shared/schemas/primitives";
import { isTauri } from "@/shared/lib/tauri";
import { getServerUrl } from "@/shared/lib/serverConfig";
import {
  dateRangeSchema,
  monthSchema,
  payslipSchema,
  reportPathSchema,
  type DateRangeInput,
  type PayslipInput,
} from "../schemas/reportSchema";

function generate(command: string, body?: Record<string, unknown>): Promise<string> {
  return apiCall("POST", `/${command}`, body, reportPathSchema);
}

export function generateShiftReport(shiftId: number) {
  return generate("generate_shift_report", { shiftId });
}

export function generateDailyReport(date: string) {
  return generate("generate_daily_report", { date });
}

export function generateDayBookReport(date: string) {
  return generate("generate_day_book_report", { date });
}

export function generateMonthlyReport(month: string) {
  return generate("generate_monthly_report", { month: monthSchema.parse(month) });
}

export function generatePayslipReport(input: PayslipInput) {
  return generate("generate_payslip_report", { input: payslipSchema.parse(input) });
}

export function generatePayrollSummaryReport(month: string) {
  return generate("generate_payroll_summary_report", { month: monthSchema.parse(month) });
}

export function generateDoctorPerformanceReport(range: DateRangeInput) {
  return generate("generate_doctor_performance_report", {
    input: dateRangeSchema.parse(range),
  });
}

export function generateExpenseReport(range: DateRangeInput) {
  return generate("generate_expense_report", { input: dateRangeSchema.parse(range) });
}

/** Opens a generated PDF in the system's default viewer. */
export function openReport(path: string): Promise<void> {
  return openPath(path);
}

/**
 * Tauri gets the one generated file path; the web SPA downloads the same PDF
 * from the authenticated named route and opens it in a browser tab.
 */
export async function printVisitPacket(visitId: number): Promise<void> {
  const id = idSchema.parse(visitId);
  if (isTauri() && (await getServerUrl()) === null) {
    const path = await apiCall("POST", "/print_packet", { visitId: id }, reportPathSchema);
    await openReport(path);
    return;
  }

  const blob = await apiDownload(`/print-packet/${id}`);
  const url = URL.createObjectURL(blob);
  const anchor = document.createElement("a");
  anchor.href = url;
  anchor.target = "_blank";
  anchor.rel = "noopener,noreferrer";
  document.body.appendChild(anchor);
  anchor.click();
  anchor.remove();
  window.setTimeout(() => URL.revokeObjectURL(url), 60_000);
}
