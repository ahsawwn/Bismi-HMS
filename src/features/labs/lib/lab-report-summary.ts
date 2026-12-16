import { classifyResult, parseNumericResult } from "../components/result-entry/range-status";
import type { DeltaFlag, LabInterpretation, ReportLabHistory } from "../schemas/labHistorySchema";
import type { LabOrderItem } from "../schemas/labSchema";
import type { LabReportSources } from "./lab-report-input";

/** `low`/`high` for a non-critical item, or `critical_low`/`critical_high` for a critical one. */
function flagOf(item: LabOrderItem): "low" | "high" | "critical_low" | "critical_high" | null {
  const range = item.referenceRange;
  if (item.isCritical) {
    if (item.refusedAt || item.resultValue == null || item.resultValue.trim() === "") return null;
    const n = parseNumericResult(item.resultValue);
    if (n === null || !range) return null;
    if (range.criticalLow != null && n < range.criticalLow) return "critical_low";
    if (range.criticalHigh != null && n > range.criticalHigh) return "critical_high";
    return null;
  }
  const status = classifyResult(item.refusedAt ? null : item.resultValue, range);
  return status === "low" || status === "high" ? status : null;
}

type ItemClassification = "normal" | "abnormal" | "unclassifiable";

/**
 * Whether an item's result is in range, out of range, or cannot be judged at all (refused,
 * blank/pending, a free-typed non-Positive/Negative value, or any other unparseable result).
 * A server-flagged critical value (`isCritical`) is always abnormal, since it is already past
 * the test's panic bounds. Reused by `atAGlanceOf` so the "all normal" claim and the critical/
 * abnormal counts are always computed the same way.
 */
function classifyItem(item: LabOrderItem): ItemClassification {
  if (item.isCritical) return "abnormal";
  if (item.refusedAt) return "unclassifiable";
  const raw = item.resultValue;
  if (raw == null || raw.trim() === "") return "unclassifiable";
  const value = raw.trim();
  if (item.resultType === "positive_negative") {
    const normalized = value.toLowerCase();
    if (normalized === "negative") return "normal";
    if (normalized === "positive") return "abnormal";
    return "unclassifiable";
  }
  const status = classifyResult(value, item.referenceRange);
  if (status == null) return "unclassifiable";
  return status === "normal" ? "normal" : "abnormal";
}

const SEVERITY_ORDER: Record<LabInterpretation["severity"], number> = { urgent: 0, warning: 1, note: 2 };

/** Reviewed interpretations matched to each item's current flag direction, urgent first. */
export function interpretationRowsOf(sources: LabReportSources) {
  const { order, priorHistory } = sources;
  const rows = order.items.flatMap((item) => {
    const flag = flagOf(item);
    if (!flag) return [];
    const matches = priorHistory.interpretations.filter(
      (row) => row.labTestId === item.labTestId && row.flag === flag,
    );
    return matches.map((row) => ({
      testName: item.testName,
      result: item.resultValue,
      shortMeaning: row.shortMeaning,
      longMeaning: row.longMeaning,
      severity: row.severity,
    }));
  });
  return rows.sort((a, b) => SEVERITY_ORDER[a.severity] - SEVERITY_ORDER[b.severity]);
}

/** Total/abnormal/critical test counts for the report header. */
export function atAGlanceOf(sources: LabReportSources) {
  const items = sources.order.items;
  const totalTests = items.length;
  const classifications = items.map(classifyItem);
  const abnormalCount = classifications.filter((c) => c === "abnormal").length;
  const unclassifiableCount = classifications.filter((c) => c === "unclassifiable").length;
  const criticalCount = items.filter((item) => item.isCritical).length;
  return {
    totalTests,
    abnormalCount,
    criticalCount,
    reviewedCount: totalTests - unclassifiableCount,
    // Only true when every item was actually judged in range — never claimed on the strength
    // of silence (a refused/pending/unparseable result must never read as "normal").
    allNormal: totalTests > 0 && abnormalCount === 0 && unclassifiableCount === 0,
  };
}

/** Passthrough of the server's delta-change flags, already keyed by test code. */
export function deltaFlagsOf(priorHistory: ReportLabHistory): Record<string, DeltaFlag> {
  return priorHistory.deltaFlags;
}
