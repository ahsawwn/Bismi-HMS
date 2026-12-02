import { apiCall } from "@/shared/lib/api";
import { shiftWorkQuerySchema, type ShiftWorkQuery } from "@/features/shifts/schemas/shiftSchema";
import { reportPathSchema } from "../schemas/reportSchema";
import { openReport } from "./reportApi";

/** Admin-only A4: every shift in the range with worked hours, pauses and lateness. */
export function generateShiftHistoryPath(query: ShiftWorkQuery): Promise<string> {
  return apiCall(
    "POST",
    "/generate_shift_history_report",
    { input: shiftWorkQuerySchema.parse(query) },
    reportPathSchema,
  );
}

export async function generateShiftHistoryReport(query: ShiftWorkQuery): Promise<string> {
  const path = await generateShiftHistoryPath(query);
  await openReport(path);
  return path;
}
