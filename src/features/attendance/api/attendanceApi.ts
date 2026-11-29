import { z } from "zod";

import { apiCall } from "@/shared/lib/api";
import {
  attendanceRangeSchema,
  attendanceRecordSchema,
  attendanceSchema,
  otpCodeSchema,
  rosterRowSchema,
  shiftCloseOtpSchema,
  type Attendance,
  type AttendanceRange,
  type AttendanceRecord,
  type RosterRow,
  type ShiftCloseOtp,
} from "../schemas/attendanceSchema";

export function getMyAttendance(): Promise<Attendance | null> {
  return apiCall("GET", "/get_my_attendance", undefined, attendanceSchema.nullable());
}

export function checkIn(): Promise<Attendance> {
  return apiCall("POST", "/check_in", {}, attendanceSchema);
}

export function checkOut(otpCode: string): Promise<Attendance> {
  return apiCall(
    "POST",
    "/check_out",
    { input: { otpCode: otpCodeSchema.parse(otpCode) } },
    attendanceSchema,
  );
}

export function getAttendanceRoster(): Promise<RosterRow[]> {
  return apiCall("GET", "/attendance_roster", undefined, z.array(rosterRowSchema));
}

export function createShiftCloseOtp(userId: number): Promise<ShiftCloseOtp> {
  return apiCall("POST", "/create_shift_close_otp", { input: { userId } }, shiftCloseOtpSchema);
}

export function listAttendance(range: AttendanceRange): Promise<AttendanceRecord[]> {
  return apiCall(
    "POST",
    "/list_attendance",
    { input: attendanceRangeSchema.parse(range) },
    z.array(attendanceRecordSchema),
  );
}
