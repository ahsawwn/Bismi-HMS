import { invokeCommand } from "@/shared/lib/tauri";
import { dashboardSummarySchema } from "../schemas/dashboardSchema";

export async function getDashboardSummary() {
  const result = await invokeCommand<unknown>("get_dashboard_summary");
  if (!result.ok) throw new Error(result.error.message);
  return dashboardSummarySchema.parse(result.data);
}
