import { z } from "zod";

import { apiCall } from "@/shared/lib/api";
import {
  createPrescriptionSchema,
  prescriptionSchema,
  updatePrescriptionSchema,
  type CreatePrescriptionInput,
  type Prescription,
  type UpdatePrescriptionInput,
} from "../schemas/prescriptionSchema";

const listSchema = z.array(prescriptionSchema);

export function listVisitPrescriptions(visitId: number): Promise<Prescription[]> {
  return apiCall("GET", "/list_prescriptions", { visitId }, listSchema);
}

export function listPatientPrescriptions(patientId: number): Promise<Prescription[]> {
  return apiCall("GET", "/list_patient_prescriptions", { patientId }, listSchema);
}

export function getPrescription(id: number): Promise<Prescription> {
  return apiCall("GET", "/get_prescription", { id }, prescriptionSchema);
}

export function createPrescription(input: CreatePrescriptionInput): Promise<Prescription> {
  return apiCall(
    "POST",
    "/create_prescription",
    { input: createPrescriptionSchema.parse(input) },
    prescriptionSchema,
  );
}

export function updatePrescription(
  id: number,
  input: UpdatePrescriptionInput,
): Promise<Prescription> {
  return apiCall(
    "POST",
    "/update_prescription",
    { id, input: updatePrescriptionSchema.parse(input) },
    prescriptionSchema,
  );
}

export function deletePrescription(id: number): Promise<boolean> {
  return apiCall("POST", "/delete_prescription", { id }, z.boolean());
}
