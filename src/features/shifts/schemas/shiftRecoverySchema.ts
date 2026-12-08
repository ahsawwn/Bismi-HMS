import { z } from "zod";

import { idSchema } from "@/shared/schemas/primitives";

/** `data` of a SHIFT_ALREADY_OPEN error (`shift_service::recovery::already_open`). */
export const shiftAlreadyOpenSchema = z.object({
  existing_shift_id: idSchema,
  state: z.enum(["active", "paused", "orphaned"]),
  opened_at: z.string(),
  business_date: z.string(),
  can_resume: z.boolean(),
  can_close: z.boolean(),
});

export type ShiftAlreadyOpen = z.infer<typeof shiftAlreadyOpenSchema>;

/** Close from the recovery dialog: with a cash count, or admin without one. */
export const closeOrphanedShiftSchema = z.object({
  shiftId: idSchema,
  closingCashPaise: z.number().int().min(0).nullable(),
  otpCode: z.string().trim().nullable(),
  /** The attendance station's 6-digit code (QR attendance on). */
  qrCode: z.string().trim().nullable().optional(),
  adminOverride: z.boolean(),
  notes: z.string().trim().max(200).nullable(),
});

export type CloseOrphanedShiftInput = z.infer<typeof closeOrphanedShiftSchema>;

/** Pause reasons set by the server, not picked in the pause dialog. */
export const SYSTEM_PAUSE_LABELS: Record<string, string> = {
  logged_out: "you signed out",
  session_expired: "your sign-in expired",
};
