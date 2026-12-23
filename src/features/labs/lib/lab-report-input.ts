import { differenceInYears, parseISO } from "date-fns";

import type { Patient } from "@/features/patients/schemas/patientSchema";
import type { PrintPreferences } from "@/features/settings/schemas/settingsSchema";
import type { Visit } from "@/features/visits/schemas/visitSchema";
import { EXPECTED_NEGATIVE } from "@/shared/lib/labReport/data";
import { priorDatesNote, trendText } from "@/shared/lib/labReport/trend";
import { formatRange } from "../components/result-entry/range-status";
import type { ReportLabHistory, TestHistory } from "../schemas/labHistorySchema";
import type { LabOrder, LabOrderItem, LabProfile, LabTest } from "../schemas/labSchema";
import { atAGlanceOf, deltaFlagsOf, interpretationRowsOf } from "./lab-report-summary";

export interface LabReportSources {
  order: LabOrder;
  visit: Visit;
  patient: Patient | null;
  /** Earlier results of the same patient per test (`get_lab_history_for_report`). */
  priorHistory: ReportLabHistory;
  tests: LabTest[];
  profiles: LabProfile[];
  signatory: Pick<
    PrintPreferences,
    "pathologistName" | "pathologistPmdc" | "accreditationText" | "reportFooterExtra"
  >;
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
  const method = sources.priorHistory.meta.testMethods.find((m) => m.labTestId === item.labTestId);
  return {
    name: item.testName,
    code: test?.code ?? history?.testCode ?? null,
    category: test?.category ?? profile?.category ?? null,
    profile: profile?.name ?? null,
    result: item.refusedAt ? `Refused: ${item.refusedReason ?? "no reason given"}` : item.resultValue,
    unit: range?.unit ?? test?.unit ?? null,
    reference: referenceOf(item, test),
    refMin: range?.minValue ?? null,
    refMax: range?.maxValue ?? null,
    criticalLow: range?.criticalLow ?? null,
    criticalHigh: range?.criticalHigh ?? null,
    method: method?.method ?? null,
    note: item.resultNotes,
    calculated: item.isCalculated,
    manualOverrideReason: item.manualOverrideReason ?? null,
    history: pointsOf(history),
    trend: trendOf(item, history),
  };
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
    accreditation_text: signatory.accreditationText,
    report_footer_extra: signatory.reportFooterExtra,
    qr_data_uri: priorHistory.meta.qrDataUri,
    show_trend: priorHistory.enabled,
    prior_dates_note: priorDatesNote(priorDates),
    tests: order.items.map((item) => testRow(item, sources)),
    atAGlance: atAGlanceOf(sources),
    interpretationRows: interpretationRowsOf(sources),
    deltaFlags: deltaFlagsOf(priorHistory),
  };
}
