import type { LabTest } from "../schemas/labSchema";

/** The catalog's fixed categories. Stored values are matched loosely, so the
 *  seeded lower-case "hematology" and "urinalysis" fall into the right tab. */
export const LAB_CATEGORIES = [
  "Hematology",
  "Biochemistry",
  "Serology",
  "Microbiology",
  "Pathology",
  "Urine",
] as const;
export type LabCategory = (typeof LAB_CATEGORIES)[number];

export const SAMPLE_TYPES = ["Blood", "Serum", "Plasma", "Urine", "Stool", "Swab", "CSF", "Sputum"];

export function canonicalCategory(raw: string | null | undefined): LabCategory | null {
  const value = raw?.trim().toLowerCase() ?? "";
  if (!value) return null;
  if (value.startsWith("urin")) return "Urine";
  if (value.startsWith("haem") || value.startsWith("hem")) return "Hematology";
  return LAB_CATEGORIES.find((c) => c.toLowerCase() === value) ?? null;
}

export const TEST_FILTERS = [
  { value: "all", label: "All" },
  { value: "numeric", label: "Numeric" },
  { value: "text", label: "Text" },
  { value: "calculated", label: "Calculated" },
  { value: "no-ranges", label: "No ranges" },
  { value: "inactive", label: "Inactive" },
  { value: "in-house", label: "In-house only" },
  { value: "external", label: "External (IDC) only" },
] as const;
export type TestFilter = (typeof TEST_FILTERS)[number]["value"];

export function matchesFilter(test: LabTest, filter: TestFilter): boolean {
  switch (filter) {
    case "numeric":
      return test.resultType === "numeric" && !test.formula;
    case "text":
      return test.resultType !== "numeric";
    case "calculated":
      return Boolean(test.formula);
    case "no-ranges":
      return test.ranges.length === 0;
    case "inactive":
      return !test.active;
    case "in-house":
      return !test.isExternal;
    case "external":
      return test.isExternal;
    default:
      return true;
  }
}

export function matchesQuery(test: LabTest, query: string): boolean {
  const q = query.trim().toLowerCase();
  return !q || test.name.toLowerCase().includes(q) || (test.code ?? "").toLowerCase().includes(q);
}

/** Counts per category tab ("All" plus each fixed category; others only in All). */
export function categoryCounts(tests: LabTest[]): Record<string, number> {
  const counts: Record<string, number> = { All: tests.length };
  for (const category of LAB_CATEGORIES) counts[category] = 0;
  for (const test of tests) {
    const category = canonicalCategory(test.category);
    if (category) counts[category] += 1;
  }
  return counts;
}

export const RESULT_TYPE_LABELS: Record<LabTest["resultType"], string> = {
  numeric: "Numeric",
  text: "Text",
  positive_negative: "Positive / Negative",
};
