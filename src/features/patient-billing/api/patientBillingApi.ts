import { openPath } from "@tauri-apps/plugin-opener";
import { z } from "zod";

import { apiCall, apiDownload } from "@/shared/lib/api";
import { openPdfBlob } from "@/shared/lib/pdf";
import { getServerUrl } from "@/shared/lib/serverConfig";
import { isTauri } from "@/shared/lib/tauri";
import {
  billingChargeSchema, billingSummarySchema, bulkCollectResultSchema, bulkCollectSchema,
  chargeFilterSchema, outstandingPatientSchema, patientPaymentsSchema,
  type BulkCollectInput, type ChargeFilter,
} from "../schemas/patientBillingSchema";

export function getBillingSummary(patientId: number) {
  return apiCall("GET", "/get_patient_billing_summary", { patientId }, billingSummarySchema);
}

export function listPatientCharges(patientId: number, filter: ChargeFilter) {
  const input = chargeFilterSchema.parse(filter);
  return apiCall("POST", "/list_patient_charges", { patientId, input }, z.array(billingChargeSchema));
}

export function listPatientPayments(patientId: number) {
  return apiCall("GET", "/list_patient_payments", { patientId }, patientPaymentsSchema);
}

export function listOutstandingPatients(since: string | null) {
  return apiCall("GET", "/list_outstanding_patients", { since }, z.array(outstandingPatientSchema));
}

export function collectBulkPayments(input: BulkCollectInput) {
  return apiCall(
    "POST", "/collect_bulk_payments", { input: bulkCollectSchema.parse(input) }, bulkCollectResultSchema,
  );
}

/** The desktop opens the generated file; browsers download the same statement. */
export async function printPatientStatement(patientId: number, fromDate: string, toDate: string) {
  if (isTauri() && (await getServerUrl()) === null) {
    const input = { patientId, fromDate, toDate };
    const path = await apiCall("POST", "/generate_patient_statement_pdf", { input }, z.string().min(1));
    await openPath(path);
    return;
  }
  const query = new URLSearchParams({ from: fromDate, to: toDate });
  const blob = await apiDownload(`/patient-statement/${patientId}?${query.toString()}`);
  await openPdfBlob(blob, `patient-${patientId}-statement.pdf`);
}
