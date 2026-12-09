import { LabTestBrowser } from "@/features/labs/components/test-browser/LabTestBrowser";
import { SelectionChips } from "@/features/labs/components/test-browser/SelectionChips";
import { formatMoney } from "@/shared/lib/utils";
import type { WalkinLabFlow } from "../hooks/useWalkinLabFlow";

/** The shared grouped test list (Tests · Profiles · Frequently ordered) with prices. */
export function WalkinTestsStep({ flow }: { flow: WalkinLabFlow }) {
  const { selection } = flow;
  return (
    <div className="space-y-4">
      <LabTestBrowser
        tests={flow.tests.data}
        profiles={flow.profiles.data}
        loading={flow.tests.isPending || flow.profiles.isPending}
        selection={selection}
        showPrices
      />
      <div className="space-y-2 rounded-lg border bg-muted/30 p-3">
        <div className="flex items-center justify-between text-sm">
          <span className="font-medium">
            Added · {selection.count} item{selection.count === 1 ? "" : "s"}
          </span>
          <span className="font-semibold tabular">{formatMoney(flow.total)}</span>
        </div>
        <SelectionChips tests={flow.tests.data} profiles={flow.profiles.data} selection={selection} showPrices />
      </div>
    </div>
  );
}
