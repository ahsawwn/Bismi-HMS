import { differenceInYears, parseISO } from "date-fns";

import type { Patient } from "@/features/patients/schemas/patientSchema";
import type { PrintPreferences } from "@/features/settings/schemas/settingsSchema";
import type { Visit } from "@/features/visits/schemas/visitSchema";
import { EXPECTED_NEGATIVE } from "@/shared/lib/labReport/data";
import { formatRange } from "../components/result-entry/range-status";
import type { LabOrder, LabOrderItem, LabProfile, LabTest } from "../schemas/labSchema";

export interface LabReportSources {
  order: LabOrder;
  visit: Visit;
  patient: Patient | null;
  /** Every order of the patient; only earlier completed ones become history. */
  patientOrders: LabOrder[];
  tests: LabTest[];
  profiles: LabProfile[];
  signatory: Pick<PrintPreferences, "pathologistName" | "pathologistPmdc">;
}

/** The day the result was finished; `completedAt` is hospital time, `orderedAt` is UTC. */
function orderDate(order: LabOrder): string {
  return (order.completedAt ?? order.orderedAt).slice(0, 10);
}

function isEarlier(a: LabOrder, b: LabOrder): boolean {
  const left = a.completedAt ?? a.orderedAt;
  const right = b.completedAt ?? b.orderedAt;
  return left === right ? a.id < b.id : left < right;
}

function ageOf({ patient, visit, order }: LabReportSources): number | null {
  if (!patient?.dateOfBirth) return visit.patientAge ?? patient?.ageYears ?? null;
  return differenceInYears(parseISO(orderDate(order)), parseISO(patient.dateOfBirth));
}

/** Earlier plain-number results of the same test, oldest first. */
function historyOf(item: LabOrderItem, { order, patientOrders }: LabReportSources) {
  return patientOrders
    .filter((other) => other.status === "completed" && other.id !== order.id)
    .filter((other) => isEarlier(other, order))
    .sort((a, b) => (isEarlier(a, b) ? -1 : 1))
    .flatMap((other) =>
      other.items
        .filter((old) => old.labTestId === item.labTestId && !old.refusedAt)
        .map((old) => ({ date: orderDate(other), raw: old.resultValue?.replace(/,/g, "").trim() })),
    )
    .filter(({ raw }) => Boolean(raw) && Number.isFinite(Number(raw)))
    .map(({ date, raw }) => ({ date, value: Number(raw) }));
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
    history: historyOf(item, sources),
  };
}

/** The lab_report_a4 template's input (see shared/lib/labReport/data.ts). */
export function labReportInput(sources: LabReportSources): Record<string, unknown> {
  const { order, visit, patient, signatory } = sources;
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
    tests: order.items.map((item) => testRow(item, sources)),
  };
}
