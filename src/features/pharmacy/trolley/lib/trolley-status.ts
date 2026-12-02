import { toIsoDate } from "@/shared/components/ui/date-picker";
import type { StatusKind } from "@/shared/components/ui/status-badge";
import type { TrolleyBatch, TrolleyItem } from "../schemas/trolleySchema";

export type StockLevel = "ok" | "low" | "critical";

/** Critical when nothing usable is left, low below the minimum. Expired stock does not count. */
export function stockLevel(item: Pick<TrolleyItem, "usableQty" | "minQty">): StockLevel {
  if (item.usableQty === 0) return "critical";
  if (item.usableQty < item.minQty) return "low";
  return "ok";
}

export const STOCK_BADGE: Record<StockLevel, { status: StatusKind; label: string }> = {
  ok: { status: "active", label: "OK" },
  low: { status: "pending", label: "Low" },
  critical: { status: "overdue", label: "Critical" },
};

export type ExpiryLevel = "expired" | "critical" | "warning" | "ok";

export function expiryLevel(
  batch: Pick<TrolleyBatch, "daysToExpiry">,
  warningDays: number,
  criticalDays: number,
): ExpiryLevel {
  if (batch.daysToExpiry < 0) return "expired";
  if (batch.daysToExpiry <= criticalDays) return "critical";
  if (batch.daysToExpiry <= warningDays) return "warning";
  return "ok";
}

export const EXPIRY_BADGE: Record<ExpiryLevel, { status: StatusKind; label: string }> = {
  expired: { status: "overdue", label: "Expired" },
  critical: { status: "unpaid", label: "Expires soon" },
  warning: { status: "pending", label: "Expiring" },
  ok: { status: "active", label: "OK" },
};

/** Today's local date as YYYY-MM-DD. */
export const todayIso = () => toIsoDate(new Date());

export function formatQty(qty: number, unit: string): string {
  return `${qty} ${unit}${qty === 1 || unit.endsWith("s") ? "" : "s"}`;
}
