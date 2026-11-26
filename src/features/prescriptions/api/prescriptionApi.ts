import { z } from "zod";

import { invokeCommand } from "@/shared/lib/tauri";
import {
  createPrescriptionSchema,
  prescriptionSchema,
  updatePrescriptionSchema,
  type CreatePrescriptionInput,
  type Prescription,
  type UpdatePrescriptionInput,
} from "../schemas/prescriptionSchema";

async function call(command: string, args?: Record<string, unknown>): Promise<unknown> {
  const result = await invokeCommand<unknown>(command, args);
  if (!result.ok) throw new Error(result.error.message);
  return result.data;
}

const listSchema = z.array(prescriptionSchema);

export async function listVisitPrescriptions(visitId: number): Promise<Prescription[]> {
  return listSchema.parse(await call("list_prescriptions", { visitId }));
}

export async function listPatientPrescriptions(patientId: number): Promise<Prescription[]> {
  return listSchema.parse(await call("list_patient_prescriptions", { patientId }));
}

export async function getPrescription(id: number): Promise<Prescription> {
  return prescriptionSchema.parse(await call("get_prescription", { id }));
}

export async function createPrescription(input: CreatePrescriptionInput): Promise<Prescription> {
  return prescriptionSchema.parse(
    await call("create_prescription", { input: createPrescriptionSchema.parse(input) })
  );
}

export async function updatePrescription(
  id: number,
  input: UpdatePrescriptionInput
): Promise<Prescription> {
  return prescriptionSchema.parse(
    await call("update_prescription", { id, input: updatePrescriptionSchema.parse(input) })
  );
}

export async function deletePrescription(id: number): Promise<boolean> {
  return z.boolean().parse(await call("delete_prescription", { id }));
}
