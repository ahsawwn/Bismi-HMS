import type { FrequentLabTest } from "../../api/labFrequentApi";
import type { LabTest } from "../../schemas/labSchema";
import { testMatches } from "./browse";
import { TestRow } from "./TestRow";
import type { TestSelection } from "./useTestSelection";

/** This month's most-ordered tests, one tap to add. */
export function FrequentList({
  frequent,
  tests,
  query,
  selection,
  showPrices,
  readOnly,
}: {
  frequent: FrequentLabTest[] | undefined;
  tests: LabTest[];
  query: string;
  selection: TestSelection;
  showPrices: boolean;
  readOnly: boolean;
}) {
  const byId = new Map(tests.map((t) => [t.id, t]));
  const rows = (frequent ?? [])
    .map((f) => ({ test: byId.get(f.labTestId), count: f.orderCount }))
    .filter((r): r is { test: LabTest; count: number } => !!r.test && r.test.active && testMatches(r.test, query));
  if (rows.length === 0) {
    return (
      <p className="py-8 text-center text-sm text-muted-foreground">
        {frequent === undefined
          ? "Loading…"
          : frequent.length > 0
            ? "No frequently ordered test matches."
            : "No tests ordered this month yet."}
      </p>
    );
  }
  return (
    <div className="space-y-0.5 rounded-md border p-1">
      {rows.map(({ test, count }) => (
        <TestRow
          key={test.id}
          test={test}
          selection={selection}
          showPrices={showPrices}
          readOnly={readOnly}
          hint={`${count}× this month`}
        />
      ))}
    </div>
  );
}
