import { TriangleAlert } from "lucide-react";

import { Label } from "@/shared/components/ui/label";
import { ControlledMoneyInput } from "@/shared/components/ui/money-input";
import { FormMessage } from "@/shared/components/ui/form";
import { formatMoney } from "@/shared/lib/utils";
import { bundleSavings } from "../../lib/lab-profile-form";

/** Billing-only block: never render for doctor/lab (callers gate on canViewBilling). */
export function ProfilePricing({
  testsSumPaise,
  pricePaise,
  onPriceChange,
  canSetPrice,
  error,
}: {
  testsSumPaise: number;
  pricePaise: number;
  onPriceChange: (paise: number) => void;
  canSetPrice: boolean;
  error?: string | null;
}) {
  const { saved, percent } = bundleSavings(testsSumPaise, pricePaise);
  return (
    <div className="space-y-3 rounded-lg border bg-muted/40 p-3 text-sm">
      <div className="grid gap-1.5 sm:max-w-60">
        <Label>Bundle price</Label>
        {canSetPrice ? (
          <ControlledMoneyInput value={pricePaise} onChange={onPriceChange} />
        ) : (
          <span className="tabular font-medium">{formatMoney(pricePaise)}</span>
        )}
        {error && <FormMessage>{error}</FormMessage>}
      </div>
      <p className="tabular flex flex-wrap gap-x-3 gap-y-1 border-t pt-3">
        <span>Sum of tests: <strong>{formatMoney(testsSumPaise)}</strong></span>
        <span aria-hidden="true">·</span>
        <span>Bundle price: <strong>{formatMoney(pricePaise)}</strong></span>
        {pricePaise > 0 && saved > 0 && (
          <>
            <span aria-hidden="true">·</span>
            <span className="text-primary">Saves: <strong>{formatMoney(saved)} ({percent}%)</strong></span>
          </>
        )}
      </p>
      {pricePaise === 0 && !canSetPrice && (
        <p className="text-xs text-muted-foreground">No bundle price yet — ordering charges each test separately.</p>
      )}
      {pricePaise > 0 && saved < 0 && (
        <p className="flex items-center gap-1.5 text-xs text-destructive">
          <TriangleAlert className="size-3.5" />
          Unusual — the bundle costs {formatMoney(-saved)} more than the tests separately.
        </p>
      )}
    </div>
  );
}
