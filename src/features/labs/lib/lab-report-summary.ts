import { classifyResult } from "../components/result-entry/range-status";
import type { DeltaFlag, LabInterpretation, ReportLabHistory } from "../schemas/labHistorySchema";
import type { LabOrderItem } from "../schemas/labSchema";
import type { LabReportSources } from "./lab-report-input";

/** `low`/`high` for a non-critical item, or `critical_low`/`critical_high` for a critical one. */
function flagOf(item: LabOrderItem): "low" | "high" | "critical_low" | "critical_high" | null {
  const range = item.referenceRange;
  if (item.isCritical) {
    if (item.refusedAt || item.resultValue == null || item.resultValue.trim() === "") return null;
    const n = Number(item.resultValue.trim());
    if (!Number.isFinite(n) || !range) return null;
    if (range.criticalLow != null && n < range.criticalLow) return "critical_low";
    if (range.criticalHigh != null && n > range.criticalHigh) return "critical_high";
    return null;
  }
  const status = classifyResult(item.refusedAt ? null : item.resultValue, range);
  return status === "low" || status === "high" ? status : null;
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
  const abnormalCount = items.filter((item) => {
    const status = classifyResult(item.refusedAt ? null : item.resultValue, item.referenceRange);
    return status === "low" || status === "high" || item.isCritical;
  }).length;
  const criticalCount = items.filter((item) => item.isCritical).length;
  return {
    totalTests,
    abnormalCount,
    criticalCount,
    allNormal: abnormalCount === 0,
  };
}

/** Passthrough of the server's delta-change flags, already keyed by test code. */
export function deltaFlagsOf(priorHistory: ReportLabHistory): Record<string, DeltaFlag> {
  return priorHistory.deltaFlags;
}
