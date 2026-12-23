import { Siren } from "lucide-react";

import { Button } from "@/shared/components/ui/button";
import { StatusBadge } from "@/shared/components/ui/status-badge";
import { STOCK_BADGE, stockLevel } from "../lib/trolley-status";
import type { TrolleyItem } from "../schemas/trolleySchema";

/** Everything below its minimum, emptiest first, with a restock button on each row. */
export function CriticalStockPanel({ items, onRestock }: { items: TrolleyItem[]; onRestock: (item: TrolleyItem) => void }) {
  const short = items
    .filter((item) => item.active && stockLevel(item) !== "ok")
    .sort((a, b) => a.usableQty / Math.max(a.minQty, 1) - b.usableQty / Math.max(b.minQty, 1));
  if (short.length === 0) return null;

  return (
    <section aria-labelledby="critical-stock" className="space-y-3 rounded-xl border border-destructive/40 bg-card p-6 shadow-card">
      <h2 id="critical-stock" className="flex items-center gap-2 text-lg font-semibold">
        <Siren className="size-5 text-destructive" aria-hidden="true" /> Needs restocking
        <span className="tabular text-sm font-normal text-muted-foreground">{short.length}</span>
      </h2>
      <ul className="grid max-h-80 gap-3 overflow-y-auto sm:grid-cols-2 xl:grid-cols-3">
        {short.map((item) => {
          const badge = STOCK_BADGE[stockLevel(item)];
          return (
            <li key={item.id} className="flex items-center gap-3 rounded-lg border p-3">
              <div className="min-w-0 flex-1">
                <p className="truncate font-medium">{item.name}</p>
                <p className="tabular text-xs text-muted-foreground">
                  {item.usableQty} of {item.minQty} {item.unit}
                </p>
              </div>
              <StatusBadge status={badge.status} label={badge.label} />
              <Button size="sm" variant="outline" onClick={() => onRestock(item)}>Restock</Button>
            </li>
          );
        })}
      </ul>
    </section>
  );
}
