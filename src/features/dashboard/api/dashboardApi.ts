import { apiCall } from "@/shared/lib/api";
import { dashboardSummarySchema } from "../schemas/dashboardSchema";

export function getDashboardSummary() {
  return apiCall("GET", "/get_dashboard_summary", undefined, dashboardSummarySchema);
}
