import { z } from "zod";

import { apiCall } from "@/shared/lib/api";
import {
  admissionSchema,
  bedSchema,
  bedTransferSchema,
  createAdmissionSchema,
  createBedSchema,
  createWardSchema,
  dischargeAdmissionSchema,
  ipdSummarySchema,
  transferAdmissionSchema,
  updateBedSchema,
  updateWardSchema,
  wardSchema,
  type CreateAdmissionInput,
  type CreateBedInput,
  type CreateWardInput,
  type DischargeAdmissionInput,
  type TransferAdmissionInput,
  type UpdateBedInput,
  type UpdateWardInput,
} from "../schemas/ipdSchema";

export function listWards() {
  return apiCall("GET", "/list_wards", undefined, z.array(wardSchema));
}

export function createWard(input: CreateWardInput) {
  return apiCall("POST", "/create_ward", { input: createWardSchema.parse(input) }, wardSchema);
}

export function updateWard(id: number, input: UpdateWardInput) {
  return apiCall(
    "POST",
    "/update_ward",
    { id, input: updateWardSchema.parse(input) },
    wardSchema,
  );
}

export function listBeds() {
  return apiCall("GET", "/list_beds", undefined, z.array(bedSchema));
}

export function createBed(input: CreateBedInput) {
  return apiCall("POST", "/create_bed", { input: createBedSchema.parse(input) }, bedSchema);
}

export function updateBed(id: number, input: UpdateBedInput) {
  return apiCall("POST", "/update_bed", { id, input: updateBedSchema.parse(input) }, bedSchema);
}

export function listAdmissions() {
  return apiCall("GET", "/list_admissions", undefined, z.array(admissionSchema));
}

export function listBedTransfers() {
  return apiCall("GET", "/list_bed_transfers", undefined, z.array(bedTransferSchema));
}

export function getIpdSummary() {
  return apiCall("GET", "/get_ipd_summary", undefined, ipdSummarySchema);
}

export function admitPatient(input: CreateAdmissionInput) {
  return apiCall(
    "POST",
    "/admit_patient",
    { input: createAdmissionSchema.parse(input) },
    admissionSchema,
  );
}

export function dischargePatient(id: number, input: DischargeAdmissionInput) {
  return apiCall(
    "POST",
    "/discharge_patient",
    { id, input: dischargeAdmissionSchema.parse(input) },
    admissionSchema,
  );
}

export function transferPatient(id: number, input: TransferAdmissionInput) {
  return apiCall(
    "POST",
    "/transfer_patient",
    { id, input: transferAdmissionSchema.parse(input) },
    admissionSchema,
  );
}
