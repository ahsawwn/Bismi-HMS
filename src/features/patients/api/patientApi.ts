import { z } from "zod";

import { apiCall, apiDownload } from "@/shared/lib/api";
import { openHostPdf, openPdfBlob } from "@/shared/lib/pdf";
import { getServerUrl } from "@/shared/lib/serverConfig";
import { isTauri } from "@/shared/lib/tauri";
import {
  identityMatchesSchema,
  importReportSchema,
  openVisitSchema,
  patientHistorySchema,
  type ImportPatientRow,
} from "../schemas/patientHistorySchema";
import {
  createPatientSchema,
  patientSchema,
  patientSummarySchema,
  updatePatientSchema,
  type CreatePatientInput,
  type Patient,
  type PatientSummary,
  type UpdatePatientInput,
} from "../schemas/patientSchema";

export function listPatients(): Promise<PatientSummary[]> {
  return apiCall("GET", "/list_patients", undefined, z.array(patientSummarySchema));
}

export function searchPatients(query: string): Promise<Patient[]> {
  return apiCall("GET", "/search_patients", { query }, z.array(patientSchema));
}

export function getPatient(id: number): Promise<Patient> {
  return apiCall("GET", "/get_patient", { id }, patientSchema);
}

/** Every visit of one patient. Opening it also marks the patient as recent. */
export function getPatientHistory(patientId: number) {
  return apiCall("GET", "/get_patient_history", { patientId }, patientHistorySchema);
}

export function getPatientOpenVisit(patientId: number) {
  return apiCall("GET", "/get_patient_open_visit", { patientId }, openVisitSchema.nullable());
}

/** POST keeps the CNIC and phone out of the address and its logs. */
export function checkPatientIdentity(cnic: string | null, phone: string | null, excludeId: number | null) {
  return apiCall("POST", "/check_patient_identity", { cnic, phone, excludeId }, identityMatchesSchema);
}

export function listRecentPatients(todayOnly: boolean): Promise<Patient[]> {
  return apiCall("POST", "/list_recent_patients", { todayOnly }, z.array(patientSchema));
}

export function createPatient(input: CreatePatientInput): Promise<Patient> {
  return apiCall(
    "POST",
    "/create_patient",
    { input: createPatientSchema.parse(input) },
    patientSchema,
  );
}

export function updatePatient(id: number, input: UpdatePatientInput): Promise<Patient> {
  return apiCall(
    "POST",
    "/update_patient",
    { id, input: updatePatientSchema.parse(input) },
    patientSchema,
  );
}

export function importPatients(rows: ImportPatientRow[], dryRun: boolean) {
  return apiCall("POST", "/import_patients", { input: { rows, dryRun } }, importReportSchema);
}

/** The desktop opens the generated file; browsers download the same sheet. */
export async function printPatientSummary(patientId: number): Promise<void> {
  const doc = { kind: "patient_summary", refTable: "patient", refId: patientId } as const;
  if (isTauri() && (await getServerUrl()) === null) {
    const path = await apiCall("POST", "/generate_patient_summary", { patientId }, z.string().min(1));
    await openHostPdf(path, doc);
    return;
  }
  const blob = await apiDownload(`/patient-summary/${patientId}`);
  await openPdfBlob(blob, `patient-${patientId}-summary.pdf`, doc);
}
