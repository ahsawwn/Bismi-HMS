import type { ReactNode } from "react";

import { formatMoney } from "@/shared/lib/utils";
import type { TestSelection } from "./useTestSelection";

/** Subtotals and total, mirroring the server's charge rules (order-totals.ts). */
export function OrderSummaryPanel({
  selection,
  showPrices,
  children,
}: {
  selection: TestSelection;
  showPrices: boolean;
  children?: ReactNode;
}) {
  const { totals, count } = selection;
  const singles = selection.testIds.filter((id) => !selection.covered.has(id)).length;
  return (
    <div className="space-y-3 rounded-xl border bg-card p-4 shadow-sm">
      <h2 className="text-sm font-semibold">Summary</h2>
      <dl className="space-y-1.5 text-sm">
        <Row label={`Individual tests (${singles})`} value={showPrices ? formatMoney(totals.testsPaise) : null} />
        <Row
          label={`Profiles (${selection.profileIds.length})`}
          value={showPrices ? formatMoney(totals.profilesPaise) : null}
        />
        <div className="border-t pt-1.5">
          <Row
            label={`Total · ${count} item${count === 1 ? "" : "s"}`}
            value={showPrices ? formatMoney(totals.totalPaise) : null}
            strong
          />
        </div>
      </dl>
      {children}
    </div>
  );
}

function Row({ label, value, strong = false }: { label: string; value: string | null; strong?: boolean }) {
  return (
    <div className={strong ? "flex justify-between font-semibold" : "flex justify-between text-muted-foreground"}>
      <dt>{label}</dt>
      {value !== null && <dd className="tabular text-foreground">{value}</dd>}
    </div>
  );
}
