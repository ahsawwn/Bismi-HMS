import { useState } from "react";
import { ChevronRight } from "lucide-react";

import { cn } from "@/shared/lib/utils";
import type { TestGroup } from "./browse";
import { TestRow } from "./TestRow";
import type { TestSelection } from "./useTestSelection";

/** Tests grouped by category; each group collapses. A search opens every group. */
export function TestGroupList({
  groups,
  selection,
  showPrices,
  readOnly,
  searching,
}: {
  groups: TestGroup[];
  selection: TestSelection;
  showPrices: boolean;
  readOnly: boolean;
  searching: boolean;
}) {
  const [closed, setClosed] = useState<Set<string>>(new Set());
  if (groups.length === 0) {
    return <p className="py-8 text-center text-sm text-muted-foreground">No tests match.</p>;
  }
  function toggle(category: string) {
    setClosed((current) => {
      const next = new Set(current);
      if (next.has(category)) next.delete(category);
      else next.add(category);
      return next;
    });
  }
  return (
    <div className="space-y-2">
      {groups.map(({ category, tests }) => {
        const open = searching || !closed.has(category);
        const picked = tests.filter((t) => selection.hasTest(t.id)).length;
        return (
          <section key={category} className="rounded-md border">
            <button
              type="button"
              className="flex w-full items-center gap-2 px-3 py-2 text-left text-sm font-semibold hover:bg-accent/50"
              aria-expanded={open}
              onClick={() => toggle(category)}
            >
              <ChevronRight className={cn("size-4 transition-transform", open && "rotate-90")} />
              <span className="flex-1">{category}</span>
              <span className="tabular text-xs font-normal text-muted-foreground">
                {picked > 0 ? `${picked} added · ` : ""}{tests.length} tests
              </span>
            </button>
            {open && (
              <div className="border-t p-1">
                {tests.map((test) => (
                  <TestRow key={test.id} test={test} selection={selection} showPrices={showPrices} readOnly={readOnly} />
                ))}
              </div>
            )}
          </section>
        );
      })}
    </div>
  );
}
