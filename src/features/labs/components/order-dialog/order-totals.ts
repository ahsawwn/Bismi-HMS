import type { LabProfile, LabTest } from "../../schemas/labSchema";

export interface OrderTotals {
  profilesPaise: number;
  testsPaise: number;
  totalPaise: number;
}

/**
 * Mirrors the backend charge rules in `lab_service::create_order`:
 * a priced profile is one bundle charge, a profile priced 0 charges each of its
 * tests, and a test already covered by a selected profile is never charged twice.
 */
export function computeOrderTotals(
  profiles: LabProfile[],
  tests: LabTest[],
  profileIds: number[],
  testIds: number[],
): OrderTotals {
  const priceOf = new Map(tests.map((test) => [test.id, test.pricePaise ?? 0]));
  const covered = new Set<number>();
  let profilesPaise = 0;
  for (const profileId of new Set(profileIds)) {
    const profile = profiles.find((item) => item.id === profileId);
    if (!profile) continue;
    const bundle = profile.pricePaise ?? 0;
    if (bundle > 0) profilesPaise += bundle;
    for (const testId of profile.testIds) {
      if (covered.has(testId)) continue;
      covered.add(testId);
      if (bundle <= 0) profilesPaise += priceOf.get(testId) ?? 0;
    }
  }
  let testsPaise = 0;
  for (const testId of new Set(testIds)) {
    if (!covered.has(testId)) testsPaise += priceOf.get(testId) ?? 0;
  }
  return { profilesPaise, testsPaise, totalPaise: profilesPaise + testsPaise };
}
