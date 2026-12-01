import { z } from "zod";

import { apiCall } from "@/shared/lib/api";
import { admissionSchema } from "@/features/ipd/schemas/ipdSchema";
import {
  convertIvToIpdSchema,
  createIvRecordingSchema,
  ivRecordingSchema,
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
