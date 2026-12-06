import { HandCoins } from "lucide-react";

import { Button } from "@/shared/components/ui/button";
import { Card, CardContent } from "@/shared/components/ui/card";
import { Skeleton } from "@/shared/components/ui/skeleton";
import { cn, formatMoney } from "@/shared/lib/utils";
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
      <div className="grid gap-3 sm:grid-cols-2 lg:grid-cols-4">
        {[0, 1, 2, 3].map((key) => <Skeleton key={key} className="h-24" />)}
      </div>
    );
  }
  const outstanding = summary.outstandingPaise;
  return (
    <div className="grid gap-3 sm:grid-cols-2 lg:grid-cols-4">
      <Figure label="Total billed" value={formatMoney(summary.totalBilledPaise)} />
      <Figure label="Total paid" value={formatMoney(summary.totalPaidPaise)} />
      <Card className="py-4">
        <CardContent className="space-y-2 px-4">
          <p className="text-xs text-muted-foreground">Outstanding</p>
          <p className={cn("text-2xl font-semibold tabular", outstandingTone(outstanding))}>
            {formatMoney(outstanding)}
          </p>
          {onPayAll && outstanding > 0 && (
            <Button size="sm" onClick={onPayAll}>
              <HandCoins /> Pay all outstanding
            </Button>
          )}
        </CardContent>
      </Card>
      <Figure
        label="Age"
        value={summary.oldestUnpaidDate ? `Oldest unpaid: ${daysSince(summary.oldestUnpaidDate)} days` : "Nothing unpaid"}
        hint={summary.oldestUnpaidDate ? formatDisplayDate(summary.oldestUnpaidDate) : undefined}
      />
    </div>
  );
}

function Figure({ label, value, hint }: { label: string; value: string; hint?: string }) {
  return (
    <Card className="py-4">
      <CardContent className="space-y-1 px-4">
        <p className="text-xs text-muted-foreground">{label}</p>
        <p className="text-lg font-semibold tabular">{value}</p>
        {hint && <p className="text-xs text-muted-foreground">{hint}</p>}
      </CardContent>
    </Card>
  );
}
