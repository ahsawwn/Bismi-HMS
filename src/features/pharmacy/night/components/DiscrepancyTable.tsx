import { formatDisplayDate } from "@/shared/components/ui/date-picker";
import { cn } from "@/shared/lib/utils";
import type { DiscrepancyLine } from "../schemas/nightSchema";

/** Received − dispensed − discarded − returned − on hand per item. Zero is clean. */
export function DiscrepancyTable({ lines, showDate = true }: { lines: DiscrepancyLine[]; showDate?: boolean }) {
  if (lines.length === 0) return <p className="text-sm text-muted-foreground">Nothing to reconcile.</p>;
  return (
    <div className="overflow-x-auto">
      <table className="w-full text-sm">
        <thead className="text-left text-xs text-muted-foreground">
          <tr>
            {showDate && <th className="py-1 pr-2 font-medium">Night of</th>}
            <th className="py-1 pr-2 font-medium">Item</th>
            {["Received", "Dispensed", "Discarded", "Returned", "On hand", "Gap"].map((h) => (
              <th key={h} className="py-1 pl-2 text-right font-medium">{h}</th>
            ))}
          </tr>
        </thead>
        <tbody>
          {lines.map((line) => (
            <tr key={`${line.cycleId}-${line.nightItemId}`} className={cn("border-t", line.gap !== 0 && "bg-destructive/10")}>
              {showDate && <td className="tabular py-1.5 pr-2">{formatDisplayDate(line.businessDate)}</td>}
              <td className="py-1.5 pr-2">{line.itemName}</td>
              {[line.received, line.dispensed, line.discarded, line.returned, line.onHand].map((value, index) => (
                <td key={index} className="tabular py-1.5 pl-2 text-right">{value}</td>
              ))}
              <td className={cn("tabular py-1.5 pl-2 text-right font-semibold", line.gap !== 0 && "text-destructive")}>
                {line.gap}
              </td>
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}
