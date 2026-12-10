import { z } from "zod";

import { apiCall } from "@/shared/lib/api";
import {
  compensationSchema,
  dayEarningsSchema,
  earningsVisitSchema,
  type Compensation,
  type DayEarnings,
  type DoctorCompensationInput,
  type EarningsVisit,
  type StaffCompensationInput,
} from "../schemas/earningsSchema";

export function getDoctorCompensation(doctorId: number): Promise<Compensation> {
  return apiCall("GET", "/get_doctor_compensation", { doctorId }, compensationSchema);
}

export function saveDoctorCompensation(doctorId: number, input: DoctorCompensationInput): Promise<Compensation> {
  return apiCall("POST", "/save_doctor_compensation", { doctorId, input }, compensationSchema);
}

export function getStaffCompensation(staffId: number): Promise<Compensation> {
  return apiCall("GET", "/get_staff_compensation", { staffId }, compensationSchema);
}

export function saveStaffCompensation(staffId: number, input: StaffCompensationInput): Promise<Compensation> {
  return apiCall("POST", "/save_staff_compensation", { staffId, input }, compensationSchema);
}

export function getAllEarningsForDate(date: string): Promise<DayEarnings> {
  return apiCall("GET", "/get_all_earnings_for_date", { date }, dayEarningsSchema);
}

export function getEarningsVisits(subjectType: string, subjectId: number, date: string): Promise<EarningsVisit[]> {
  return apiCall("GET", "/get_earnings_visits", { subjectType, subjectId, date }, z.array(earningsVisitSchema));
}
