import { cn } from "@/shared/lib/utils";
import { BLOOD_GROUPS, COMPONENTS, type InventoryCell } from "../schemas/bloodbankSchema";
import { componentLabel } from "../lib/bloodbank";

/**
 * One tile per group with units per component: green ok, amber below threshold, red none.
 * The group badge follows red-cell stock (`lowRedCells`), so plasma never hides a red-cell shortage.
 */
export function StockMatrix({ cells, threshold, lowRedCells }: {
  cells: InventoryCell[];
  threshold: number;
  lowRedCells: { bloodGroup: string; available: number }[];
}) {
  const available = (group: string, component: string) =>
    cells
      .filter((cell) => cell.status === "available" && cell.bloodGroup === group && cell.component === component)
      .reduce((sum, cell) => sum + cell.count, 0);
  const tone = (count: number) =>
    count === 0
      ? "bg-destructive/10 text-destructive"
      : count < threshold
        ? "bg-amber-100 text-amber-900 dark:bg-amber-950 dark:text-amber-200"
        : "bg-emerald-100 text-emerald-900 dark:bg-emerald-950 dark:text-emerald-200";

  return (
    <ul className="grid gap-4 sm:grid-cols-2 xl:grid-cols-4">
      {BLOOD_GROUPS.map((group) => {
        const counts = COMPONENTS.map((component) => ({ component, count: available(group, component) }));
        const total = counts.reduce((sum, item) => sum + item.count, 0);
        const low = lowRedCells.find((row) => row.bloodGroup === group);
        return (
          <li key={group} className="space-y-3 rounded-xl border p-4">
            <div className="flex items-center justify-between gap-3">
              <span className={cn("flex h-14 min-w-16 items-center justify-center rounded-lg px-3 text-2xl font-semibold tracking-tight", tone(low ? low.available : threshold))}>
                {group}
              </span>
              <span className="text-right">
                <span className="tabular block text-2xl leading-7 font-semibold">{total}</span>
                <span className="text-xs text-muted-foreground">{total === 1 ? "unit" : "units"}</span>
              </span>
            </div>
            <dl className="space-y-1.5 text-sm">
              {counts.map(({ component, count }) => (
                <div key={component} className="flex items-center justify-between gap-2">
                  <dt className="truncate text-muted-foreground">{componentLabel(component)}</dt>
                  <dd className={cn("tabular min-w-8 rounded-md px-2 py-0.5 text-center text-xs font-medium", tone(count))}>{count}</dd>
                </div>
              ))}
            </dl>
          </li>
        );
      })}
    </ul>
  );
}
