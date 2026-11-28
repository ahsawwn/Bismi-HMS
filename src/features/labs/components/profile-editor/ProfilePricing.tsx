import { Label } from "@/shared/components/ui/label";
import { ControlledMoneyInput } from "@/shared/components/ui/money-input";
import { formatMoney } from "@/shared/lib/utils";
import { bundleSavings } from "../../lib/lab-profile-form";

/** Billing-only block: never render for doctor/lab (callers gate on canViewBilling). */
export function ProfilePricing({
  testsSumPaise,
  pricePaise,
  onPriceChange,
  canSetPrice,
}: {
  testsSumPaise: number;
  pricePaise: number;
  onPriceChange: (paise: number) => void;
  canSetPrice: boolean;
}) {
  const { saved, percent } = bundleSavings(testsSumPaise, pricePaise);
  return (
    <div className="space-y-3 rounded-md bg-muted p-3 text-sm">
      <div className="flex items-center justify-between">
        <span>Sum of member tests</span>
        <span className="tabular font-medium">{formatMoney(testsSumPaise)}</span>
      </div>
      <div className="grid gap-1.5">
        <Label>Bundle price</Label>
        {canSetPrice ? (
          <ControlledMoneyInput value={pricePaise} onChange={onPriceChange} />
        ) : (
          <span className="tabular font-medium">{formatMoney(pricePaise)}</span>
        )}
        <p className="text-xs text-muted-foreground">
          {pricePaise === 0
            ? "No bundle price — ordering charges each test separately."
            : saved > 0
              ? `Saves ${formatMoney(saved)} (${percent}%)`
              : saved < 0
                ? `Costs ${formatMoney(-saved)} more than the tests separately`
                : "Same as the tests separately"}
        </p>
      </div>
    </div>
  );
}
