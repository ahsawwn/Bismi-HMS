import { z } from "zod";

import { invokeCommand } from "@/shared/lib/tauri";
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

async function call(command: string, args?: Record<string, unknown>): Promise<unknown> {
  const result = await invokeCommand<unknown>(command, args);
  if (!result.ok) throw new Error(result.error.message);
  return result.data;
}

export async function listPatients(): Promise<PatientSummary[]> {
  return z.array(patientSummarySchema).parse(await call("list_patients"));
}

export async function searchPatients(query: string): Promise<Patient[]> {
  return z.array(patientSchema).parse(await call("search_patients", { query }));
}

export async function getPatient(id: number): Promise<Patient> {
  return patientSchema.parse(await call("get_patient", { id }));
}

export async function createPatient(input: CreatePatientInput): Promise<Patient> {
  return patientSchema.parse(
    await call("create_patient", { input: createPatientSchema.parse(input) })
  );
}

export async function updatePatient(
  id: number,
  input: UpdatePatientInput
): Promise<Patient> {
  return patientSchema.parse(
    await call("update_patient", { id, input: updatePatientSchema.parse(input) })
  );
}
