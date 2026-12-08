import { Check, Plus } from "lucide-react";

import { Badge } from "@/shared/components/ui/badge";
import { Button } from "@/shared/components/ui/button";
import { formatMoney } from "@/shared/lib/utils";
import type { LabTest } from "../../schemas/labSchema";
import type { TestSelection } from "./useTestSelection";

/** One test: name, code, price and a one-tap Add (tap again to remove). */
export function TestRow({
  test,
  selection,
  showPrices,
  readOnly,
  hint,
}: {
  test: LabTest;
  selection: TestSelection;
  showPrices: boolean;
  readOnly: boolean;
  hint?: string;
}) {
  const covered = selection.covered.has(test.id);
  const added = selection.hasTest(test.id);
  return (
    <div className="flex min-h-11 items-center gap-3 rounded-md px-2 py-1.5 hover:bg-accent/50">
      <div className="min-w-0 flex-1">
        <p className="truncate text-sm font-medium">{test.name}</p>
        <p className="truncate text-xs text-muted-foreground">
          {[test.code, test.sampleType, hint].filter(Boolean).join(" · ") || "—"}
        </p>
      </div>
      {showPrices && <span className="tabular shrink-0 text-sm">{formatMoney(test.pricePaise ?? 0)}</span>}
      {covered ? (
        <Badge variant="outline" className="shrink-0">In profile</Badge>
      ) : readOnly ? null : added ? (
        <Button type="button" size="sm" variant="secondary" className="w-20 shrink-0" onClick={() => selection.removeTest(test.id)}>
          <Check /> Added
        </Button>
      ) : (
        <Button type="button" size="sm" variant="outline" className="w-20 shrink-0" onClick={() => selection.addTest(test.id)}>
          <Plus /> Add
        </Button>
      )}
    </div>
  );
}
