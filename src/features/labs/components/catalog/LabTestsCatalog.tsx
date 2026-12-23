import { useMemo, useState } from "react";
import { FlaskConical, MousePointerClick } from "lucide-react";

import { EmptyState } from "@/shared/components/layout/EmptyState";
import { Skeleton } from "@/shared/components/ui/skeleton";
import { useLabTests } from "../../hooks/useLabs";
import { canonicalCategory, categoryCounts, matchesFilter, matchesQuery, type TestFilter } from "../../lib/lab-catalog";
import { BulkBar } from "./BulkBar";
import { CatalogToolbar } from "./CatalogToolbar";
import { TestCard } from "./TestCard";
import { TestDetailPanel } from "./TestDetailPanel";

/** Two-pane catalog: filtered test cards on the left, the open test on the right. */
export function LabTestsCatalog({
  canManage,
  isAdmin,
  showPrice,
  emptyAction,
}: {
  canManage: boolean;
  isAdmin: boolean;
  showPrice: boolean;
  emptyAction?: React.ReactNode;
}) {
  const tests = useLabTests();
  const [category, setCategory] = useState("All");
  const [query, setQuery] = useState("");
  const [filter, setFilter] = useState<TestFilter>("all");
  const [openId, setOpenId] = useState<number | null>(null);
  const [selecting, setSelecting] = useState(false);
  const [selected, setSelected] = useState<Set<number>>(new Set());

  const all = useMemo(() => tests.data ?? [], [tests.data]);
  const counts = useMemo(() => categoryCounts(all), [all]);
  const visible = useMemo(
    () =>
      all.filter(
        (t) =>
          (category === "All" || canonicalCategory(t.category) === category) &&
          matchesFilter(t, filter) &&
          matchesQuery(t, query),
      ),
    [all, category, filter, query],
  );
  const open = all.find((t) => t.id === openId) ?? visible[0] ?? null;

  if (tests.isPending) {
    return (
      <div className="grid gap-2">
        {Array.from({ length: 6 }, (_, i) => <Skeleton key={i} className="h-20 w-full" />)}
      </div>
    );
  }
  if (all.length === 0) {
    return (
      <EmptyState
        icon={FlaskConical}
        title="No lab tests yet"
        description={canManage ? "Add a test, or seed the common Pakistani panel." : "Ask a manager to add tests."}
        action={emptyAction}
      />
    );
  }

  const check = (id: number, on: boolean) =>
    setSelected((prev) => {
      const next = new Set(prev);
      if (on) next.add(id);
      else next.delete(id);
      return next;
    });

  return (
    <div className="space-y-4">
      <CatalogToolbar
        category={category}
        onCategory={setCategory}
        counts={counts}
        query={query}
        onQuery={setQuery}
        filter={filter}
        onFilter={setFilter}
        selecting={selecting}
        onSelecting={(on) => {
          setSelecting(on);
          if (!on) setSelected(new Set());
        }}
        canBulk={canManage}
      />
      <div className="grid grid-cols-1 items-start gap-4 lg:grid-cols-[minmax(0,2fr)_minmax(0,3fr)]">
        <div className="space-y-2">
          <p className="text-xs text-muted-foreground">
            {visible.length} of {all.length} tests
          </p>
          <div className="grid max-h-[70vh] grid-cols-1 gap-2 overflow-y-auto pr-1">
            {visible.map((test) => (
              <TestCard
                key={test.id}
                test={test}
                active={!selecting && open?.id === test.id}
                showPrice={showPrice}
                selecting={selecting}
                checked={selected.has(test.id)}
                onOpen={() => setOpenId(test.id)}
                onCheck={(on) => check(test.id, on)}
              />
            ))}
            {visible.length === 0 && (
              <p className="rounded-lg border border-dashed p-6 text-center text-sm text-muted-foreground">
                No tests match these filters.
              </p>
            )}
          </div>
        </div>
        <div className="lg:sticky lg:top-4">
          {open ? (
            <TestDetailPanel
              test={open}
              canManage={canManage}
              isAdmin={isAdmin}
              showPrice={showPrice}
              onDeleted={() => setOpenId(null)}
            />
          ) : (
            <EmptyState icon={MousePointerClick} title="Pick a test" description="Its details open here." />
          )}
        </div>
      </div>
      {selecting && (
        <BulkBar selectedIds={[...selected]} isAdmin={isAdmin} onClear={() => setSelected(new Set())} />
      )}
    </div>
  );
}
