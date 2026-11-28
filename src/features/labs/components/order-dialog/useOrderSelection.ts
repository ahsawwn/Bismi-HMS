import { useMemo } from "react";

import type { LabProfile, LabTest } from "../../schemas/labSchema";
import { computeOrderTotals } from "./order-totals";

const byName = <T extends { name: string }>(a: T, b: T) => a.name.localeCompare(b.name);

/** Derives the filtered lists, profile coverage and totals for the lab order dialog. */
export function useOrderSelection(
  tests: LabTest[] | undefined,
  profiles: LabProfile[] | undefined,
  query: string,
  selectedProfiles: number[],
  selectedTests: number[],
) {
  const q = query.trim().toLowerCase();
  const availableTests = useMemo(
    () => (tests ?? []).filter((t) => t.active && t.name.toLowerCase().includes(q)).sort(byName),
    [tests, q],
  );
  const availableProfiles = useMemo(
    () =>
      (profiles ?? [])
        .filter((p) => p.active && (p.name.toLowerCase().includes(q) || p.description?.toLowerCase().includes(q)))
        .sort(byName),
    [profiles, q],
  );
  const coveredIds = useMemo(() => {
    const ids = new Set<number>();
    for (const id of selectedProfiles) profiles?.find((p) => p.id === id)?.testIds.forEach((t) => ids.add(t));
    return ids;
  }, [selectedProfiles, profiles]);
  const totals = useMemo(
    () => computeOrderTotals(profiles ?? [], tests ?? [], selectedProfiles, selectedTests),
    [profiles, tests, selectedProfiles, selectedTests],
  );
  const extraTests = selectedTests.filter((id) => !coveredIds.has(id)).length;
  return { availableTests, availableProfiles, coveredIds, totals, extraTests, count: selectedProfiles.length + extraTests };
}
