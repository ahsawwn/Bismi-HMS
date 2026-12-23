import { CalendarClock, CheckCircle2, HandCoins, Receipt, Wallet } from "lucide-react";

import { Button } from "@/shared/components/ui/button";
import { StatCard } from "@/shared/components/layout/StatCard";
import { Skeleton } from "@/shared/components/ui/skeleton";
import { formatMoney } from "@/shared/lib/utils";
import { formatDisplayDate } from "@/shared/components/ui/date-picker";
import { daysSince, outstandingTone } from "../lib/billing";
import type { BillingSummary } from "../schemas/patientBillingSchema";

/** Billed, paid, outstanding (coloured by size) and how old the debt is. */
export function BillingSummaryCards({
  summary, onPayAll,
}: {
  summary: BillingSummary | undefined;
  /** Absent when the user cannot take money. */
  onPayAll?: () => void;
}) {
  if (!summary) {
    return (
      <div className="grid gap-4 sm:grid-cols-2 xl:grid-cols-4">
        {[0, 1, 2, 3].map((key) => <Skeleton key={key} className="h-24" />)}
      </div>
    );
  }
  const outstanding = summary.outstandingPaise;
  return (
    <div className="grid gap-4 sm:grid-cols-2 xl:grid-cols-4">
      <StatCard icon={Receipt} label="Total billed" value={formatMoney(summary.totalBilledPaise)} />
      <StatCard icon={CheckCircle2} label="Total paid" value={formatMoney(summary.totalPaidPaise)} />
      <StatCard
        icon={Wallet}
        label="Outstanding"
        value={formatMoney(outstanding)}
        valueClassName={outstandingTone(outstanding)}
        action={onPayAll && outstanding > 0 && (
          <Button size="sm" onClick={onPayAll}>
            <HandCoins /> Pay all outstanding
          </Button>
        )}
      />
      <StatCard
        icon={CalendarClock}
        label="Oldest unpaid"
        value={summary.oldestUnpaidDate ? `${daysSince(summary.oldestUnpaidDate)} days` : "Nothing unpaid"}
        hint={summary.oldestUnpaidDate ? formatDisplayDate(summary.oldestUnpaidDate) : undefined}
      />
    </div>
  );
}
