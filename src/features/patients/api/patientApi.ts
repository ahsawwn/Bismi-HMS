import { z } from "zod";

import { apiCall } from "@/shared/lib/api";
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

export function createPatient(input: CreatePatientInput): Promise<Patient> {
  return apiCall(
    "POST",
    "/create_patient",
    { input: createPatientSchema.parse(input) },
    patientSchema,
  );
}

export function updatePatient(
  id: number,
  input: UpdatePatientInput,
): Promise<Patient> {
  return apiCall(
    "POST",
    "/update_patient",
    { id, input: updatePatientSchema.parse(input) },
    patientSchema,
  );
}
