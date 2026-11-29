import { z } from "zod";

/** Timestamps are UTC `YYYY-MM-DD HH:MM:SS` from SQLite `datetime('now')`. */
export const attendanceSchema = z.object({
  id: z.number().int(),
  userId: z.number().int(),
  businessDate: z.string(),
  checkInAt: z.string(),
  checkOutAt: z.string().nullable(),
  checkInIp: z.string().nullable(),
  checkOutIp: z.string().nullable(),
  workedMinutes: z.number().int().nullable(),
});

export type Attendance = z.infer<typeof attendanceSchema>;

export const rosterRowSchema = z.object({
  userId: z.number().int(),
  username: z.string(),
  fullName: z.string(),
  roleCode: z.string(),
  roleLabel: z.string(),
  attendance: attendanceSchema.nullable(),
});

export type RosterRow = z.infer<typeof rosterRowSchema>;

export const shiftCloseOtpSchema = z.object({
  id: z.number().int(),
  userId: z.number().int(),
  code: z.string().regex(/^\d{6}$/),
  expiresAt: z.string(),
});

export type ShiftCloseOtp = z.infer<typeof shiftCloseOtpSchema>;

export const otpCodeSchema = z
  .string()
  .trim()
  .regex(/^\d{6}$/, "Enter the 6-digit code from reception");

export const checkOutFormSchema = z.object({ otpCode: otpCodeSchema });

export type CheckOutFormInput = z.infer<typeof checkOutFormSchema>;

export type DutyStatus = "on-duty" | "checked-out" | "absent";

export function dutyStatus(attendance: Attendance | null): DutyStatus {
  if (!attendance) return "absent";
  return attendance.checkOutAt ? "checked-out" : "on-duty";
}

/** One row of the admin attendance history (`list_attendance`). */
export const attendanceRecordSchema = attendanceSchema.extend({
  fullName: z.string(),
  roleLabel: z.string(),
  shiftCloseOtpUsed: z.boolean(),
});

export type AttendanceRecord = z.infer<typeof attendanceRecordSchema>;

/** Inclusive ISO business-date range. */
export const attendanceRangeSchema = z
  .object({
    from: z.string().regex(/^\d{4}-\d{2}-\d{2}$/),
    to: z.string().regex(/^\d{4}-\d{2}-\d{2}$/),
  })
  .refine((range) => range.from <= range.to, { message: "From must be on or before To" });

export type AttendanceRange = z.infer<typeof attendanceRangeSchema>;
