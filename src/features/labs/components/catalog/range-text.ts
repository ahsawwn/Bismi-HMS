import type { LabReferenceRange } from "../../schemas/labSchema";
import { monthsToYears } from "../../lib/lab-test-form";

export function whoText(range: LabReferenceRange): string {
  const gender = range.gender ? range.gender[0].toUpperCase() + range.gender.slice(1) : "Any";
  const { ageMinMonths: from, ageMaxMonths: to } = range;
  if (from === null && to === null) return gender;
  if (to !== null && to <= 1) return `${gender}, neonate`;
  const age = to === null ? `${monthsToYears(from)}y+` : `${monthsToYears(from ?? 0)}–${monthsToYears(to)}y`;
  return `${gender}, ${age}`;
}

export function valueText(range: LabReferenceRange): string {
  if (range.textRange) return range.textRange.split("|").join(" / ");
  const { minValue: min, maxValue: max } = range;
  if (min !== null && max !== null) return `${min} – ${max}`;
  if (min !== null) return `≥ ${min}`;
  if (max !== null) return `≤ ${max}`;
  return "—";
}

/** A value inside the range, for previews. */
export function sampleValue(range: LabReferenceRange | undefined): string {
  if (!range) return "—";
  if (range.textRange) return range.textRange.split("|")[0] ?? "—";
  const { minValue: min, maxValue: max } = range;
  if (min !== null && max !== null) return String(Math.round(((min + max) / 2) * 10) / 10);
  return String(min ?? max ?? "—");
}
