import { z } from "zod";

import { apiCall } from "@/shared/lib/api";
import {
  doctorSchema,
  availableDoctorSchema,
  type AvailableDoctor,
  type CreateDoctorInput,
  type Doctor,
  type UpdateDoctorInput,
} from "../schemas/doctorSchema";

export function listDoctors(): Promise<Doctor[]> {
  return apiCall("GET", "/list_doctors", undefined, z.array(doctorSchema));
}

export function listOnDutyDoctors(): Promise<Doctor[]> {
  return apiCall("GET", "/list_on_duty_doctors", undefined, z.array(doctorSchema));
}

export function listAvailableDoctors(): Promise<AvailableDoctor[]> {
  return apiCall("GET", "/list_available_doctors", undefined, z.array(availableDoctorSchema));
}

export function setDoctorDuty(id: number, onDuty: boolean, reason?: string | null): Promise<Doctor> {
  return apiCall("POST", "/set_doctor_duty", { id, onDuty, reason: reason ?? null }, doctorSchema);
}

export function createDoctor(input: CreateDoctorInput): Promise<Doctor> {
  return apiCall("POST", "/create_doctor", { input }, doctorSchema);
}

export function updateDoctor(id: number, input: UpdateDoctorInput): Promise<Doctor> {
  return apiCall("POST", "/update_doctor", { id, input }, doctorSchema);
}

export function deactivateDoctor(id: number): Promise<Doctor> {
  return apiCall("POST", "/deactivate_doctor", { id }, doctorSchema);
}
