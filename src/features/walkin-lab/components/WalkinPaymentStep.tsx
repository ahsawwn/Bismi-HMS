import { MethodSelect } from "@/features/payments/components/MethodSelect";
import { paymentMethodSchema, referencePlaceholder } from "@/features/payments/lib/methods";
import { Input } from "@/shared/components/ui/input";
import { Label } from "@/shared/components/ui/label";
import { MoneyInput } from "@/shared/components/ui/money-input";
import { formatMoney } from "@/shared/lib/utils";
import type { WalkinLabFlow } from "../hooks/useWalkinLabFlow";

/** Amount (defaults to the total), method and reference. Less than the total = part payment. */
export function WalkinPaymentStep({ flow }: { flow: WalkinLabFlow }) {
  const balance = Math.max(flow.total - flow.amountPaise, 0);
  const over = flow.amountPaise > flow.total;
  return (
    <div className="space-y-4">
      <dl className="grid grid-cols-2 gap-2 rounded-lg border bg-muted/30 p-3 text-sm">
        <dt className="text-muted-foreground">Patient</dt>
        <dd className="text-right font-medium">{flow.patient?.name ?? flow.registration.form.getValues("name")}</dd>
        <dt className="text-muted-foreground">Tests</dt>
        <dd className="text-right">{flow.selection.count}</dd>
        <dt className="text-muted-foreground">Total</dt>
        <dd className="text-right font-semibold tabular">{formatMoney(flow.total)}</dd>
      </dl>
      <div className="grid gap-4 sm:grid-cols-2">
        <div className="grid gap-1.5">
          <Label htmlFor="walkin-amount">Amount collected (PKR)</Label>
          <MoneyInput id="walkin-amount" value={flow.amountText} onChange={(e) => flow.setRupees(e.target.value)} />
          {over && <p className="mt-1.5 text-sm text-destructive">More than the total</p>}
        </div>
        <div className="grid gap-1.5">
          <Label htmlFor="walkin-method">Method</Label>
          <MethodSelect
            id="walkin-method"
            value={flow.method}
            onChange={(value) => flow.setMethod(paymentMethodSchema.parse(value))}
          />
        </div>
        {flow.method !== "cash" && (
          <div className="grid gap-1.5 sm:col-span-2">
            <Label htmlFor="walkin-reference">Reference</Label>
            <Input
              id="walkin-reference"
              maxLength={100}
              placeholder={referencePlaceholder(flow.method)}
              value={flow.reference}
              onChange={(e) => flow.setReference(e.target.value)}
            />
          </div>
        )}
      </div>
      {balance > 0 && !over && (
        <p role="status" className="rounded-lg border border-amber-500/40 bg-amber-500/10 p-3 text-sm">
          Part payment: {formatMoney(balance)} stays due and must be paid before the results are collected.
          The slip shows the balance.
        </p>
      )}
    </div>
  );
}
