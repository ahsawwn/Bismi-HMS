import { Badge } from "@/shared/components/ui/badge";
import { Checkbox } from "@/shared/components/ui/checkbox";
import { formatMoney } from "@/shared/lib/utils";
import type { LabTest } from "../../schemas/labSchema";

export function TestsTab({
  tests,
  loading,
  selectedIds,
  coveredIds,
  onToggle,
  showPrices,
}: {
  tests: LabTest[];
  loading: boolean;
  selectedIds: number[];
  /** Tests already included by a selected profile: shown checked and locked. */
  coveredIds: Set<number>;
  onToggle: (id: number, checked: boolean) => void;
  showPrices: boolean;
}) {
  return (
    <div className="max-h-72 space-y-1 overflow-y-auto rounded-md border p-2">
      {loading && <p className="py-4 text-center text-sm text-muted-foreground">Loading tests…</p>}
      {!loading && tests.length === 0 && (
        <p className="py-4 text-center text-sm text-muted-foreground">
          No active tests found. Add tests from the Labs page.
        </p>
      )}
      {tests.map((test) => {
        const covered = coveredIds.has(test.id);
        return (
          <label
            key={test.id}
            htmlFor={`lab-test-${test.id}`}
            className="flex cursor-pointer items-center gap-3 rounded-md px-2 py-2 hover:bg-accent"
          >
            <Checkbox
              id={`lab-test-${test.id}`}
              checked={covered || selectedIds.includes(test.id)}
              disabled={covered}
              onCheckedChange={(checked) => onToggle(test.id, checked === true)}
            />
            <span className="min-w-0 flex-1">
              <span className="block text-sm font-medium">{test.name}</span>
              <span className="block text-xs text-muted-foreground">
                {[test.category, test.sampleType].filter(Boolean).join(" · ") || "General"}
              </span>
            </span>
            {covered && <Badge variant="outline">In profile</Badge>}
            {showPrices && !covered && (
              <span className="tabular text-sm">{formatMoney(test.pricePaise ?? 0)}</span>
            )}
          </label>
        );
      })}
    </div>
  );
}
