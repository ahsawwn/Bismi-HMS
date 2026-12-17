import type { LabOrderItem, LabReferenceRange } from "../../schemas/labSchema";

export type RangeStatus = "low" | "normal" | "high";

/** A result string as a number; strips thousands-separator commas first ("15,000" → 15000). */
export function parseNumericResult(value: string): number | null {
  const n = Number(value.replace(/,/g, "").trim());
  return Number.isFinite(n) ? n : null;
}

/** Classifies a numeric result against the resolved range; null when not comparable. */
export function classifyResult(value: string | null | undefined, range: LabReferenceRange | null | undefined): RangeStatus | null {
  if (!range || value == null || value.trim() === "") return null;
  const n = parseNumericResult(value);
  if (n === null) return null;
  if (range.minValue == null && range.maxValue == null) return null;
  if (range.minValue != null && n < range.minValue) return "low";
  if (range.maxValue != null && n > range.maxValue) return "high";
  return "normal";
}

/** Human-readable reference range, e.g. "13 – 17 g/dL", "< 200 mg/dL". */
export function formatRange(range: LabReferenceRange | null | undefined): string | null {
  if (!range) return null;
  const unit = range.unit ? ` ${range.unit}` : "";
  const { minValue: min, maxValue: max } = range;
  if (min != null && max != null) return `${min} – ${max}${unit}`;
  if (max != null) return `< ${max}${unit}`;
  if (min != null) return `> ${min}${unit}`;
  return range.textRange ? range.textRange.split("|").join(" / ") : null;
}

/** Options for text / positive-negative results. textRange is split on "|", then ",", then "/". */
export function textOptions(item: Pick<LabOrderItem, "resultType" | "referenceRange">): string[] {
  const raw = item.referenceRange?.textRange?.trim() ?? "";
  const sep = raw.includes("|") ? "|" : raw.includes(",") ? "," : "/";
  const parsed = raw ? raw.split(sep).map((s) => s.trim()).filter(Boolean) : [];
  if (parsed.length > 0) return parsed;
  return item.resultType === "positive_negative" ? ["Positive", "Negative"] : [];
}
