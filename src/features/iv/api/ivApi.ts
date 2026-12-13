import { z } from "zod";

import { apiCall } from "@/shared/lib/api";
import { admissionSchema } from "@/features/ipd/schemas/ipdSchema";
import { vitalsSchema } from "@/features/nursing/schemas/nursingSchema";
import {
  convertIvToIpdSchema,
  createIvRecordingSchema,
  ivAdditiveSchema,
  ivFluidSchema,
  ivNoteSchema,
  ivRecordingSchema,
  wardIvOrderSchema,
  type ConvertIvToIpdInput,
  type CreateIvRecordingInput,
} from "../schemas/ivSchema";

export function listPendingIvRecordings() {
  return apiCall("GET", "/list_pending_iv_recordings", undefined, z.array(ivRecordingSchema));
}

export function listVisitIvRecordings(visitId: number) {
  return apiCall(
    "GET",
    "/list_visit_iv_recordings",
    { visitId },
    z.array(ivRecordingSchema),
  );
}

export function listPatientIvRecordings(patientId: number) {
  return apiCall("GET", "/list_patient_iv_recordings", { patientId }, z.array(ivRecordingSchema));
}

export function createIvRecording(input: CreateIvRecordingInput) {
  return apiCall(
    "POST",
    "/create_iv_recording",
    { input: createIvRecordingSchema.parse(input) },
    ivRecordingSchema,
  );
}

export function convertIvToIpd(input: ConvertIvToIpdInput) {
  return apiCall(
    "POST",
    "/convert_iv_to_ipd",
    { input: convertIvToIpdSchema.parse(input) },
    admissionSchema,
  );
}

export function listIvFluids() {
  return apiCall("GET", "/list_iv_fluids", undefined, z.array(ivFluidSchema));
}

export function listIvAdditives() {
  return apiCall("GET", "/list_iv_additives", undefined, z.array(ivAdditiveSchema));
}

export function listWardIvOrders(wardId: number) {
  return apiCall("GET", "/list_ward_iv_orders", { wardId }, z.array(wardIvOrderSchema));
}

export function listDoctorActiveIvOrders() {
  return apiCall("GET", "/list_doctor_active_iv_orders", undefined, z.array(wardIvOrderSchema));
}

export function pauseIvOrder(ivOrderId: number, reason: string | null) {
  return apiCall("POST", "/pause_iv_order", { ivOrderId, reason }, ivRecordingSchema);
}

export function resumeIvOrder(ivOrderId: number) {
  return apiCall("POST", "/resume_iv_order", { ivOrderId }, ivRecordingSchema);
}

export function addIvNote(ivOrderId: number, note: string) {
  return apiCall("POST", "/add_iv_note", { ivOrderId, note }, ivNoteSchema);
}

export function listIvNotes(ivOrderId: number) {
  return apiCall("GET", "/list_iv_notes", { ivOrderId }, z.array(ivNoteSchema));
}

export function getIvVitals(ivOrderId: number) {
  return apiCall("GET", "/get_iv_vitals", { ivOrderId }, z.array(vitalsSchema));
}
