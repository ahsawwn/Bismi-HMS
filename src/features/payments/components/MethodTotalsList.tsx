import { formatMoney } from "@/shared/lib/utils";
import { PAYMENT_METHODS, type PaymentMethod } from "../lib/methods";
import type { MethodTotals } from "../schemas/paymentSchema";

/** Net receipts per method with a total; `exclude` leaves a method out of both. */
export function MethodTotalsList({
  totals, exclude,
}: {
  totals: MethodTotals;
  exclude?: PaymentMethod;
}) {
  const rows = PAYMENT_METHODS.filter((method) => method.value !== exclude);
  const sum = rows.reduce((total, method) => total + (totals[method.value] ?? 0), 0);
  return (
    <dl className="space-y-1 text-sm">
      {rows.map((method) => (
        <div key={method.value} className="flex justify-between gap-4">
          <dt className="text-muted-foreground">{method.label}</dt>
          <dd className="tabular">{formatMoney(totals[method.value] ?? 0)}</dd>
        </div>
      ))}
      <div className="flex justify-between gap-4 border-t pt-1 font-medium">
        <dt>Total</dt>
        <dd className="tabular">{formatMoney(sum)}</dd>
      </div>
    </dl>
  );
}
