import { Checkbox } from "@/shared/components/ui/checkbox";
import { formatDisplayDate } from "@/shared/components/ui/date-picker";
import { FieldError } from "@/shared/components/ui/form";
import { Label } from "@/shared/components/ui/label";
import { MoneyInput, rupeesFromPaise } from "@/shared/components/ui/money-input";
import { formatMoney } from "@/shared/lib/utils";
import type { BulkCollectForm } from "../hooks/useBulkCollectForm";

/** The charges being paid, oldest first, with per-charge amounts when not in full. */
export function BulkChargeList({ form }: { form: BulkCollectForm }) {
  return (
    <div className="space-y-2">
      <div className="flex flex-wrap items-center justify-between gap-2">
        <p className="text-sm font-medium">Charges (paid oldest first)</p>
        <Label className="flex items-center gap-2 font-normal">
          <Checkbox
            checked={form.payInFull}
            onCheckedChange={(checked) => form.setPayInFull(checked === true)}
          />
          Pay in full
        </Label>
      </div>
      <ul className="divide-y rounded-md border">
        {form.amounts.map(({ charge }, index) => (
          <li key={charge.id} className="flex flex-wrap items-center gap-3 p-3 text-sm">
            <div className="min-w-0 flex-1">
              <p className="font-medium">{charge.description}</p>
              <p className="text-xs text-muted-foreground">
                {charge.invoiceNumber ?? `Visit #${charge.visitId}`} · {formatDisplayDate(charge.businessDate)}
              </p>
            </div>
            {form.payInFull ? (
              <span className="tabular">{formatMoney(charge.balancePaise)}</span>
            ) : (
              <div className="grid w-36 gap-1">
                <MoneyInput
                  aria-label={`Amount for ${charge.description}`}
                  max={rupeesFromPaise(charge.balancePaise)}
                  value={form.perCharge[charge.id] ?? rupeesFromPaise(charge.balancePaise)}
                  onChange={(event) => form.setChargeAmount(charge.id, event.target.value)}
                />
                <FieldError message={form.chargeErrors[index] ?? undefined} />
              </div>
            )}
          </li>
        ))}
      </ul>
      <div className="flex justify-between rounded-md bg-muted px-3 py-2 text-sm font-medium">
        <span>Total to collect</span>
        <span className="tabular">{formatMoney(form.total)}</span>
      </div>
    </div>
  );
}
