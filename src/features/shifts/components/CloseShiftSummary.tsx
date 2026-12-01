import { MethodTotalsList } from "@/features/payments/components/MethodTotalsList";
import { useShiftCloseSummary } from "@/features/payments/hooks/usePayments";
import { Skeleton } from "@/shared/components/ui/skeleton";
import { cn, formatMoney } from "@/shared/lib/utils";

/** Cash expected / counted / variance, then the other methods to reconcile. */
export function CloseShiftSummary({
  shiftId, countedPaise,
}: {
  shiftId: number;
  /** Null until the cashier has typed a count. */
  countedPaise: number | null;
}) {
  const summary = useShiftCloseSummary(shiftId);
  if (summary.isPending) return <Skeleton className="h-40 w-full" />;
  if (summary.isError) return <p className="text-sm text-destructive">{summary.error.message}</p>;
  const { openingCashPaise, cashReceivedPaise, expensesPaise, expectedCashPaise } = summary.data;
  const variance = countedPaise === null ? null : countedPaise - expectedCashPaise;
  return (
    <div className="space-y-3 rounded-md border p-3 text-sm">
      <dl className="space-y-1">
        <Line label="Opening cash" value={formatMoney(openingCashPaise)} />
        <Line label="Cash received" value={formatMoney(cashReceivedPaise)} />
        <Line label="Less shift expenses" value={formatMoney(expensesPaise)} />
        <Line label="Cash expected" value={formatMoney(expectedCashPaise)} strong />
        <Line label="Cash counted" value={countedPaise === null ? "—" : formatMoney(countedPaise)} />
        <Line
          label="Variance"
          value={variance === null ? "—" : formatMoney(variance)}
          strong
          alert={variance !== null && variance !== 0}
        />
      </dl>
      <div className="border-t pt-3">
        <p className="mb-1 text-xs text-muted-foreground">
          Other methods — check against statements; not part of the variance.
        </p>
        <MethodTotalsList totals={summary.data.byMethod} exclude="cash" />
      </div>
    </div>
  );
}

function Line({
  label, value, strong, alert,
}: {
  label: string;
  value: string;
  strong?: boolean;
  alert?: boolean;
}) {
  return (
    <div className={cn("flex justify-between gap-4", strong && "font-medium")}>
      <dt className={cn(!strong && "text-muted-foreground")}>{label}</dt>
      <dd className={cn("tabular", alert && "text-destructive")}>{value}</dd>
    </div>
  );
}
