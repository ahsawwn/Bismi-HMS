import { z } from "zod";

import { apiCall } from "@/shared/lib/api";
import { admissionNoteSchema, nurseOptionSchema, vitalsSchema } from "../schemas/nursingSchema";

/** Newest first, across the whole stay (bed transfers included). */
export function listVitals(admissionId: number, limit = 100) {
  return apiCall("GET", "/list_vitals", { admissionId, limit }, z.array(vitalsSchema));
}

/** Oldest first. Read-only on the desktop: nurses write them on the phone. */
export function listAdmissionNotes(admissionId: number) {
  return apiCall("GET", "/list_admission_notes", { admissionId }, z.array(admissionNoteSchema));
}

/** Nurses currently on duty and not out on a home visit — reception's picker. */
export function listOnDutyNurses() {
  return apiCall("GET", "/list_on_duty_nurses", undefined, z.array(nurseOptionSchema));
}
