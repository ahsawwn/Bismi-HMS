import { Plus, Trash2 } from "lucide-react";

import { MethodSelect } from "@/features/payments/components/MethodSelect";
import { paymentMethodSchema, referencePlaceholder } from "@/features/payments/lib/methods";
import { Button } from "@/shared/components/ui/button";
import { FieldError } from "@/shared/components/ui/form";
import { Input } from "@/shared/components/ui/input";
import { Label } from "@/shared/components/ui/label";
import { MoneyInput, rupeesFromPaise } from "@/shared/components/ui/money-input";
import { cn, formatMoney } from "@/shared/lib/utils";
import type { BulkCollectForm } from "../hooks/useBulkCollectForm";

/** One or more payments (method + amount + reference) that must add up to the total. */
export function SplitPayments({ form }: { form: BulkCollectForm }) {
  return (
    <div className="space-y-3">
      {form.splits.map((split, index) => {
        const id = `split-${split.key}`;
        return (
          <div key={split.key} className="grid gap-3 rounded-md border p-3 sm:grid-cols-[1fr_1fr_1.2fr_auto]">
            <div className="grid content-start gap-1.5">
              <Label htmlFor={`${id}-amount`}>Amount (PKR)</Label>
              <MoneyInput
                id={`${id}-amount`}
                readOnly={form.single}
                value={form.single ? rupeesFromPaise(form.total) : split.rupees}
                onChange={(event) => form.updateSplit(split.key, { rupees: event.target.value })}
              />
            </div>
            <div className="grid content-start gap-1.5">
              <Label htmlFor={`${id}-method`}>Method</Label>
              <MethodSelect
                id={`${id}-method`}
                value={split.method}
                onChange={(value) => form.updateSplit(split.key, { method: paymentMethodSchema.parse(value) })}
              />
            </div>
            <div className="grid content-start gap-1.5">
              <Label htmlFor={`${id}-reference`}>Reference</Label>
              <Input
                id={`${id}-reference`}
                maxLength={100}
                disabled={split.method === "cash"}
                placeholder={split.method === "cash" ? "Not needed for cash" : referencePlaceholder(split.method)}
                value={split.method === "cash" ? "" : split.reference}
                onChange={(event) => form.updateSplit(split.key, { reference: event.target.value })}
              />
            </div>
            <div className="flex items-end">
              {!form.single && (
                <Button
                  type="button"
                  size="icon"
                  variant="ghost"
                  aria-label={`Remove payment ${index + 1}`}
                  onClick={() => form.removeSplit(split.key)}
                >
                  <Trash2 />
                </Button>
              )}
            </div>
            <FieldError message={form.splitErrors[index] ?? undefined} />
          </div>
        );
      })}
      <div className="flex flex-wrap items-center justify-between gap-2">
        <Button type="button" size="sm" variant="outline" onClick={form.addSplit} disabled={form.total <= 0}>
          <Plus /> Add another payment
        </Button>
        {!form.single && (
          <span className={cn("text-sm tabular", form.remaining === 0 ? "text-muted-foreground" : "font-medium text-destructive")}>
            Remaining to allocate: {formatMoney(form.remaining)}
          </span>
        )}
      </div>
    </div>
  );
}
