import { formatMoney } from "@/shared/lib/utils";
import type { OrderTotals } from "./order-totals";

/** Billing-only: callers render this only when canViewBilling. */
export function OrderTotal({ totals }: { totals: OrderTotals }) {
  return (
    <p className="tabular text-sm">
      Profiles: {formatMoney(totals.profilesPaise)} + Tests: {formatMoney(totals.testsPaise)} ={" "}
      <span className="font-medium">Total: {formatMoney(totals.totalPaise)}</span>
    </p>
  );
}
