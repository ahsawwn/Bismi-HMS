import { apiCall } from "@/shared/lib/api";
import { reportLabHistorySchema, type ReportLabHistory } from "../schemas/labHistorySchema";

/** Earlier results of the same patient per test of the order, for the printed report. */
export function getLabHistoryForReport(labOrderId: number): Promise<ReportLabHistory> {
  return apiCall("GET", "/get_lab_history_for_report", { labOrderId }, reportLabHistorySchema);
}
