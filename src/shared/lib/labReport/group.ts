import type { LabReportTest } from "./data";

export type Flag = "low" | "high" | "normal";
export interface ReportGroup {
  profile: string | null;
  tests: LabReportTest[];
}
export interface ReportCategory {
  name: string;
  groups: ReportGroup[];
}

/** Categories and profiles in the order they appear; loose tests come last. */
export function groupTests(tests: LabReportTest[]): ReportCategory[] {
  const categories = new Map<string, Map<string | null, LabReportTest[]>>();
  for (const test of tests) {
    const name = test.category?.trim() || "General";
    const key = [...categories.keys()].find((k) => k.toLowerCase() === name.toLowerCase()) ?? name;
    const groups = categories.get(key) ?? new Map<string | null, LabReportTest[]>();
    const profile = test.profile?.trim() || null;
    groups.set(profile, [...(groups.get(profile) ?? []), test]);
    categories.set(key, groups);
  }
  return [...categories].map(([name, groups]) => ({
    name,
    groups: [...groups]
      .map(([profile, members]) => ({ profile, tests: members }))
      .sort((a, b) => Number(a.profile === null) - Number(b.profile === null)),
  }));
}

/** The whole result as a number; "<0.5", "Positive" and blanks are not numeric. */
export function numericResult(test: LabReportTest): number | null {
  const raw = String(test.result ?? "").replace(/,/g, "").trim();
  const value = raw === "" ? Number.NaN : Number(raw);
  return Number.isFinite(value) ? value : null;
}

/** Never "normal" without a number and a range to compare it with. */
export function testFlag(test: LabReportTest): Flag | null {
  if (test.flag) return test.flag;
  const value = numericResult(test);
  const { refMin, refMax } = test;
  if (value === null || (refMin == null && refMax == null)) return null;
  if (refMin != null && value < refMin) return "low";
  if (refMax != null && value > refMax) return "high";
  return "normal";
}

/** Two or more earlier results plus this one; a single prior is no trend to chart. */
export function trendPoints(test: LabReportTest, date: string) {
  const value = numericResult(test);
  if (value === null || test.history.length < 2) return null;
  return [...test.history, { date, value }];
}
