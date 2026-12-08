import { z } from "zod";

/** Server timestamps are UTC `YYYY-MM-DD HH:MM:SS`. */
export const attendanceActionSchema = z.enum(["check_in", "check_out", "pause", "resume", "shift_close"]);
export type AttendanceAction = z.infer<typeof attendanceActionSchema>;

export const ACTION_LABELS: Record<AttendanceAction, string> = {
  check_in: "Check in",
  check_out: "Check out",
  pause: "Pause",
  resume: "Resume",
  shift_close: "Close shift",
};

export const qrSettingsSchema = z.object({
  enabled: z.boolean(),
  ttlSeconds: z.number().int(),
  refreshSeconds: z.number().int(),
  requireLan: z.boolean(),
  otpFallback: z.boolean(),
});
export type QrSettings = z.infer<typeof qrSettingsSchema>;

/** OTPs work while QR is off or the "Manual OTP fallback" setting is on. */
export function otpAllowed(settings: QrSettings | undefined): boolean {
  return !settings || !settings.enabled || settings.otpFallback;
}

export const qrTokenSchema = z.object({
  id: z.number().int(),
  deviceId: z.string(),
  manualCode: z.string().regex(/^\d{6}$/),
  createdAt: z.string(),
  expiresAt: z.string(),
  ttlSeconds: z.number().int(),
  refreshSeconds: z.number().int(),
  server: z.string().nullable(),
  payload: z.string(),
  qrDataUrl: z.string().startsWith("data:image/png;base64,"),
});
export type QrToken = z.infer<typeof qrTokenSchema>;

export const overrideRequestSchema = z.object({
  id: z.number().int(),
  userId: z.number().int(),
  fullName: z.string(),
  username: z.string(),
  action: attendanceActionSchema,
  reason: z.string().nullable(),
  shiftId: z.number().int().nullable(),
  closingCashPaise: z.number().int().nullable(),
  status: z.enum(["pending", "approved", "rejected", "cancelled"]),
  requestedAt: z.string(),
  decidedAt: z.string().nullable(),
  decidedByName: z.string().nullable(),
  decisionNote: z.string().nullable(),
});
export type OverrideRequest = z.infer<typeof overrideRequestSchema>;

export const attendanceStateSchema = z.object({
  checkedIn: z.boolean(),
  paused: z.boolean(),
  checkInAt: z.string().nullable(),
  shiftId: z.number().int().nullable(),
  shiftState: z.string().nullable(),
  worked: z.object({
    workedMinutes: z.number().int(),
    isCheckedIn: z.boolean(),
    isPaused: z.boolean(),
    currentSessionStartedAt: z.string().nullable(),
  }),
  choices: z.array(attendanceActionSchema),
  pendingOverride: overrideRequestSchema.nullable(),
  qrEnabled: z.boolean(),
});
export type AttendanceState = z.infer<typeof attendanceStateSchema>;

export const scanResultSchema = z.object({
  action: attendanceActionSchema,
  message: z.string(),
  state: attendanceStateSchema,
});
export type ScanResult = z.infer<typeof scanResultSchema>;

export const stationCodeSchema = z
  .string()
  .trim()
  .regex(/^\d{6}$/, "Enter the 6-digit code shown under the QR on the reception screen");

export interface ScanInput {
  code: string;
  action: AttendanceAction;
  closingCashPaise?: number | null;
  notes?: string | null;
}

export interface OverrideInput {
  action: AttendanceAction;
  reason: string | null;
  closingCashPaise?: number | null;
}
