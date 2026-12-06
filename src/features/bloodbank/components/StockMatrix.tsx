import { cn } from "@/shared/lib/utils";
import { BLOOD_GROUPS, COMPONENTS, type InventoryCell } from "../schemas/bloodbankSchema";
import { componentLabel } from "../lib/bloodbank";

/** Available units per group × component: green ok, amber below threshold, red none. */
export function StockMatrix({ cells, threshold }: { cells: InventoryCell[]; threshold: number }) {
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
    <div className="overflow-x-auto rounded-lg border">
      <table className="w-full text-sm">
        <thead className="bg-muted/50">
          <tr>
            <th className="px-3 py-2 text-left font-medium">Group</th>
            {COMPONENTS.map((component) => (
              <th key={component} className="px-3 py-2 text-center font-medium">{componentLabel(component)}</th>
            ))}
          </tr>
        </thead>
        <tbody>
          {BLOOD_GROUPS.map((group) => (
            <tr key={group} className="border-t">
              <th scope="row" className="px-3 py-2 text-left font-semibold">{group}</th>
              {COMPONENTS.map((component) => {
                const count = available(group, component);
                return (
                  <td key={component} className="px-2 py-1.5 text-center">
                    <span className={cn("tabular inline-block min-w-10 rounded-md px-2 py-1 font-medium", tone(count))}>
                      {count}
                    </span>
                  </td>
                );
              })}
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}
