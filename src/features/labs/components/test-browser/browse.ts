import { canonicalCategory, LAB_CATEGORIES } from "../../lib/lab-catalog";
import type { LabProfile, LabTest } from "../../schemas/labSchema";

export interface TestGroup {
  category: string;
  tests: LabTest[];
}

const OTHER = "Other";
const byName = <T extends { name: string }>(a: T, b: T) => a.name.localeCompare(b.name);

function matches(query: string, ...fields: (string | null | undefined)[]): boolean {
  const q = query.trim().toLowerCase();
  return !q || fields.some((field) => field?.toLowerCase().includes(q));
}

export function testMatches(test: LabTest, query: string): boolean {
  return matches(query, test.name, test.code, test.category);
}

/** Active tests matching the query, grouped by catalog category in a fixed order. */
export function groupTests(tests: LabTest[], query: string): TestGroup[] {
  const groups = new Map<string, LabTest[]>();
  for (const test of tests) {
    if (!test.active || !testMatches(test, query)) continue;
    const category = canonicalCategory(test.category) ?? OTHER;
    groups.set(category, [...(groups.get(category) ?? []), test]);
  }
  const order = [...LAB_CATEGORIES, OTHER] as string[];
  return order
    .filter((category) => groups.has(category))
    .map((category) => ({ category, tests: groups.get(category)!.sort(byName) }));
}

export function filterProfiles(profiles: LabProfile[], query: string): LabProfile[] {
  return profiles
    .filter((p) => p.active && matches(query, p.name, p.code, p.description))
    .sort(byName);
}

/** Sum of the profile's tests and what the bundle price saves against it. */
export function profileSavings(profile: LabProfile, priceOf: Map<number, number>) {
  const sumPaise = profile.testIds.reduce((sum, id) => sum + (priceOf.get(id) ?? 0), 0);
  const pricePaise = profile.pricePaise ?? 0;
  const bundle = pricePaise > 0 ? pricePaise : sumPaise;
  const savedPaise = pricePaise > 0 ? Math.max(0, sumPaise - pricePaise) : 0;
  const percent = sumPaise > 0 ? Math.round((savedPaise / sumPaise) * 100) : 0;
  return { sumPaise, bundlePaise: bundle, savedPaise, percent };
}
