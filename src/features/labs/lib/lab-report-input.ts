import { differenceInYears, parseISO } from "date-fns";

import type { Patient } from "@/features/patients/schemas/patientSchema";
import type { PrintPreferences } from "@/features/settings/schemas/settingsSchema";
import type { Visit } from "@/features/visits/schemas/visitSchema";
import { EXPECTED_NEGATIVE } from "@/shared/lib/labReport/data";
import { priorDatesNote, trendText } from "@/shared/lib/labReport/trend";
import { classifyResult, formatRange } from "../components/result-entry/range-status";
import type { DeltaFlag, LabInterpretation, ReportLabHistory, TestHistory } from "../schemas/labHistorySchema";
import type { LabOrder, LabOrderItem, LabProfile, LabTest } from "../schemas/labSchema";

export interface LabReportSources {
  order: LabOrder;
  visit: Visit;
  patient: Patient | null;
  /** Earlier results of the same patient per test (`get_lab_history_for_report`). */
  priorHistory: ReportLabHistory;
  tests: LabTest[];
  profiles: LabProfile[];
  signatory: Pick<PrintPreferences, "pathologistName" | "pathologistPmdc">;
}

/** The day the result was finished; `completedAt` is hospital time, `orderedAt` is UTC. */
function orderDate(order: LabOrder): string {
  return (order.completedAt ?? order.orderedAt).slice(0, 10);
}

function ageOf({ patient, visit, order }: LabReportSources): number | null {
  if (!patient?.dateOfBirth) return visit.patientAge ?? patient?.ageYears ?? null;
  return differenceInYears(parseISO(orderDate(order)), parseISO(patient.dateOfBirth));
}

function historyOf(item: LabOrderItem, { priorHistory }: LabReportSources): TestHistory | null {
  return priorHistory.tests.find((test) => test.labTestId === item.labTestId) ?? null;
}

/** Numeric points for the sparkline; values like "<0.5" have none. */
function pointsOf(history: TestHistory | null) {
  return (history?.priorResults ?? []).flatMap(({ orderDate, numericValue }) =>
    numericValue === null ? [] : [{ date: orderDate, value: numericValue }],
  );
}

function trendOf(item: LabOrderItem, history: TestHistory | null): string | null {
  if (!history) return null;
  const priors = history.priorResults.map((prior) => prior.resultValue);
  const current = item.refusedAt ? null : item.resultValue;
  const text = trendText(history.resultType === "numeric", priors, current);
  return text.startsWith("Previous:") ? text : `Trend: ${text}`;
}

/**
 * `textRange` lists the possible answers of a positive/negative or text test, not the expected
 * one, so it is never printed. Keep in step with `report_service/lab_table.rs`.
 */
function referenceOf(item: LabOrderItem, test: LabTest | undefined): string | null {
  if (item.resultType === "positive_negative") return EXPECTED_NEGATIVE;
  if (item.resultType !== "numeric") return null;
  const range = item.referenceRange;
  // The unit has its own column.
  return (range && formatRange({ ...range, unit: null })) || test?.referenceRange || null;
}

function testRow(item: LabOrderItem, sources: LabReportSources) {
  const test = sources.tests.find((row) => row.id === item.labTestId);
  const profile = sources.profiles.find((row) => row.id === item.orderedViaProfileId);
  const range = item.referenceRange;
  const history = historyOf(item, sources);
  return {
    name: item.testName,
    category: test?.category ?? profile?.category ?? null,
    profile: profile?.name ?? null,
    result: item.refusedAt ? `Refused: ${item.refusedReason ?? "no reason given"}` : item.resultValue,
    unit: range?.unit ?? test?.unit ?? null,
    reference: referenceOf(item, test),
    refMin: range?.minValue ?? null,
    refMax: range?.maxValue ?? null,
    note: item.resultNotes,
    calculated: item.isCalculated,
    history: pointsOf(history),
    trend: trendOf(item, history),
  };
}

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

function interpretationRowsOf(sources: LabReportSources) {
  const { order, priorHistory } = sources;
  const rows = order.items.flatMap((item) => {
    const flag = flagOf(item);
    if (!flag) return [];
    const matches = priorHistory.interpretations.filter(
      (row) => row.labTestId === item.labTestId && row.flag === flag,
    );
    return matches.map((row) => ({
      test_name: item.testName,
      result: item.resultValue,
      short_meaning: row.shortMeaning,
      long_meaning: row.longMeaning,
      severity: row.severity,
    }));
  });
  return rows.sort((a, b) => SEVERITY_ORDER[a.severity] - SEVERITY_ORDER[b.severity]);
}

function atAGlanceOf(sources: LabReportSources) {
  const items = sources.order.items;
  const totalTests = items.length;
  const abnormalCount = items.filter((item) => {
    const status = classifyResult(item.refusedAt ? null : item.resultValue, item.referenceRange);
    return status === "low" || status === "high" || item.isCritical;
  }).length;
  const criticalCount = items.filter((item) => item.isCritical).length;
  return {
    total_tests: totalTests,
    abnormal_count: abnormalCount,
    critical_count: criticalCount,
    all_normal: abnormalCount === 0,
  };
}

function deltaFlagsOf(priorHistory: ReportLabHistory): Record<string, DeltaFlag> {
  return priorHistory.deltaFlags;
}

/** The lab_report_a4 template's input (see shared/lib/labReport/data.ts). */
export function labReportInput(sources: LabReportSources): Record<string, unknown> {
  const { order, visit, patient, signatory, priorHistory } = sources;
  const priorDates = priorHistory.tests.flatMap((test) => test.priorResults.map((p) => p.orderDate));
  const gender = patient?.gender ?? visit.patientGender ?? "";
  return {
    patient_name: patient?.name ?? order.patientName ?? visit.patientName,
    age: ageOf(sources) ?? "",
    gender: gender.charAt(0).toUpperCase() + gender.slice(1),
    cnic: patient?.cnic ?? "",
    visit_date: orderDate(order),
    invoice_number: visit.invoiceNumber ?? "",
    lab_order_short_id: `LAB-${order.id}`,
    doctor_name: visit.doctorName ?? order.doctorName ?? "",
    pathologist_name: signatory.pathologistName,
    pathologist_pmdc: signatory.pathologistPmdc,
    show_trend: priorHistory.enabled,
    prior_dates_note: priorDatesNote(priorDates),
    tests: order.items.map((item) => testRow(item, sources)),
    at_a_glance: atAGlanceOf(sources),
    interpretation_rows: interpretationRowsOf(sources),
    delta_flags: deltaFlagsOf(priorHistory),
  };
}
