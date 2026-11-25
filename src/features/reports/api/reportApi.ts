import { openPath } from "@tauri-apps/plugin-opener";

import { invokeCommand } from "@/shared/lib/tauri";
import {
  dateRangeSchema,
  monthSchema,
  reportPathSchema,
  type DateRangeInput,
} from "../schemas/reportSchema";

async function generate(command: string, args?: Record<string, unknown>): Promise<string> {
  const result = await invokeCommand<unknown>(command, args);
  if (!result.ok) throw new Error(result.error.message);
  return reportPathSchema.parse(result.data);
}

export function generateShiftReport(shiftId: number) {
  return generate("generate_shift_report", { shiftId });
}

export function generateDailyReport(date: string) {
  return generate("generate_daily_report", { date });
}

export function generateMonthlyReport(month: string) {
  return generate("generate_monthly_report", { month: monthSchema.parse(month) });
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
