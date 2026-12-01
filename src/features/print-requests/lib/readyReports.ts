import { format, subDays } from "date-fns";

import type { LabOrderSummary } from "@/features/labs/schemas/labSchema";
import type { PrintRequest } from "../schemas/printRequestSchema";

/** Older reports stay reachable from the visit, so the list does not grow for ever. */
const RECENT_DAYS = 3;

/**
 * Completed orders whose report has not been released to reception yet, newest
 * first. `visitId` is always included: a notification may point at an older one.
 * The server stamps `completedAt` in local time.
 */
export function reportsToRequest(
  orders: readonly LabOrderSummary[],
  inbox: readonly PrintRequest[],
  visitId: number | null,
  today = new Date(),
): LabOrderSummary[] {
  const released = new Set(
    inbox.filter((request) => request.kind === "lab_report").map((request) => request.labOrderId),
  );
  const since = format(subDays(today, RECENT_DAYS - 1), "yyyy-MM-dd");
  return orders
    .filter((order) => order.status === "completed" && !released.has(order.id))
    .filter((order) => order.visitId === visitId || (order.completedAt ?? "") >= since)
    .sort((a, b) => (b.completedAt ?? "").localeCompare(a.completedAt ?? ""));
}
