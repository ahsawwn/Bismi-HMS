import { z } from "zod";

import { apiCall } from "@/shared/lib/api";
import {
  attendanceStateSchema,
  overrideRequestSchema,
  qrSettingsSchema,
  qrTokenSchema,
  scanResultSchema,
  stationCodeSchema,
  type AttendanceState,
  type OverrideInput,
  type OverrideRequest,
  type QrSettings,
  type QrToken,
  type ScanInput,
  type ScanResult,
} from "../schemas/qrAttendanceSchema";

export function getQrSettings(): Promise<QrSettings> {
  return apiCall("GET", "/get_attendance_qr_settings", undefined, qrSettingsSchema);
}

/** The attendance station's next code (reception/admin). */
export function issueAttendanceQr(deviceId: string): Promise<QrToken> {
  return apiCall("POST", "/issue_attendance_qr", { input: { deviceId } }, qrTokenSchema);
}

export function getMyAttendanceState(): Promise<AttendanceState> {
  return apiCall("GET", "/get_my_attendance_state", undefined, attendanceStateSchema);
}

/** Desktop entry of the station's 6-digit code (phones send the scanned token). */
export function scanStationCode(input: ScanInput): Promise<ScanResult> {
  return apiCall(
    "POST",
    "/scan_attendance_qr",
    {
      input: {
        code: stationCodeSchema.parse(input.code),
        action: input.action,
        closingCashPaise: input.closingCashPaise ?? null,
        notes: input.notes ?? null,
      },
    },
    scanResultSchema,
  );
}

export function requestOverride(input: OverrideInput): Promise<OverrideRequest> {
  return apiCall("POST", "/request_attendance_override", { input }, overrideRequestSchema);
}

export function cancelOverride(id: number): Promise<null> {
  return apiCall("POST", "/cancel_attendance_override", { id }, z.null());
}

export function listOverrides(pendingOnly: boolean): Promise<OverrideRequest[]> {
  return apiCall(
    "POST",
    "/list_attendance_overrides",
    { input: { pendingOnly } },
    z.array(overrideRequestSchema),
  );
}

export function decideOverride(input: { id: number; approve: boolean; note: string | null }): Promise<OverrideRequest> {
  return apiCall("POST", "/decide_attendance_override", { input }, overrideRequestSchema);
}
