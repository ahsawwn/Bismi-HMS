import { useMemo } from "react";

import type { LabProfile, LabTest } from "../../schemas/labSchema";
import { computeOrderTotals } from "../order-dialog/order-totals";

export interface SelectionValue {
  testIds: number[];
  profileIds: number[];
}

export type TestSelection = ReturnType<typeof useTestSelection>;

/**
 * Controlled selection of tests and profiles. Adding a profile drops the
 * single tests it already includes, so a test is never listed (or charged) twice.
 */
export function useTestSelection(
  tests: LabTest[] | undefined,
  profiles: LabProfile[] | undefined,
  value: SelectionValue,
  onChange: (next: SelectionValue) => void,
) {
  const { testIds, profileIds } = value;
  const covered = useMemo(() => {
    const ids = new Set<number>();
    for (const id of profileIds) profiles?.find((p) => p.id === id)?.testIds.forEach((t) => ids.add(t));
    return ids;
  }, [profileIds, profiles]);
  const totals = useMemo(
    () => computeOrderTotals(profiles ?? [], tests ?? [], profileIds, testIds),
    [profiles, tests, profileIds, testIds],
  );
  const priceOf = useMemo(() => new Map((tests ?? []).map((t) => [t.id, t.pricePaise ?? 0])), [tests]);

  return {
    testIds,
    profileIds,
    covered,
    totals,
    priceOf,
    count: testIds.filter((id) => !covered.has(id)).length + profileIds.length,
    hasTest: (id: number) => testIds.includes(id),
    hasProfile: (id: number) => profileIds.includes(id),
    addTest: (id: number) => {
      if (!testIds.includes(id) && !covered.has(id)) onChange({ testIds: [...testIds, id], profileIds });
    },
    removeTest: (id: number) => onChange({ testIds: testIds.filter((t) => t !== id), profileIds }),
    addProfile: (id: number) => {
      if (profileIds.includes(id)) return;
      const inside = new Set(profiles?.find((p) => p.id === id)?.testIds ?? []);
      onChange({ testIds: testIds.filter((t) => !inside.has(t)), profileIds: [...profileIds, id] });
    },
    removeProfile: (id: number) => onChange({ testIds, profileIds: profileIds.filter((p) => p !== id) }),
    clear: () => onChange({ testIds: [], profileIds: [] }),
  };
}
