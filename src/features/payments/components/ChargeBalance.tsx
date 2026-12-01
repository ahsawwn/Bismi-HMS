import type { VisitCharge } from "@/features/visits/schemas/visitSchema";
import { StatusBadge } from "@/shared/components/ui/status-badge";
import { formatMoney } from "@/shared/lib/utils";

type Money = Pick<VisitCharge, "amountPaise" | "paidPaise" | "balancePaise" | "status">;

export function ChargeStatusBadge({ status }: { status: VisitCharge["status"] }) {
  return <StatusBadge status={status} label={status.toUpperCase()} />;
}

/** "Rs 500.00 · Paid: Rs 200.00 · Balance: Rs 300.00"; unpaid rows skip Paid. */
export function ChargeBalance({ charge }: { charge: Money }) {
  const parts = [formatMoney(charge.amountPaise)];
  if (charge.paidPaise > 0) parts.push(`Paid: ${formatMoney(charge.paidPaise)}`);
  parts.push(`Balance: ${formatMoney(charge.balancePaise)}`);
  return (
    <span className="inline-flex flex-wrap items-center gap-2">
      <span className="tabular">{parts.join(" · ")}</span>
      <ChargeStatusBadge status={charge.status} />
    </span>
  );
}
