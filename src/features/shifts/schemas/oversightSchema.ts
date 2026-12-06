import { z } from "zod";

import { idSchema, isoDateSchema, signedMoneyPaiseSchema } from "@/shared/schemas/primitives";
import { shiftWorkRowSchema } from "./shiftSessionSchema";

/** An open or paused shift on the admin oversight page. Money-free. */
export const activeShiftRowSchema = z.object({
  shiftId: idSchema,
  userId: idSchema.nullable(),
  username: z.string().nullable(),
  fullName: z.string().nullable(),
  role: z.string().nullable(),
  shiftType: z.string(),
  businessDate: isoDateSchema,
  openedAt: z.string(),
  status: z.enum(["open", "paused"]),
  pausedAt: z.string().nullable(),
  pauseReason: z.string().nullable(),
  pausedBy: z.string().nullable(),
  workedMinutes: z.number().int().min(0),
  /** UTC start of the running session; null while paused. */
  runningSince: z.string().nullable(),
  lateMinutes: z.number().int().min(0),
  sessionCount: z.number().int().min(0),
});

export type ActiveShiftRow = z.infer<typeof activeShiftRowSchema>;

/** Admin history row: the work row plus the owner's role and cash variance at close. */
export const shiftHistoryRowSchema = shiftWorkRowSchema.extend({
  role: z.string().nullable(),
  variancePaise: signedMoneyPaiseSchema.nullable(),
});

export type ShiftHistoryRow = z.infer<typeof shiftHistoryRowSchema>;

export const shiftRangeQuerySchema = z.object({
  fromDate: isoDateSchema,
  toDate: isoDateSchema,
  userId: idSchema.nullable().optional(),
});

export type ShiftRangeQuery = z.infer<typeof shiftRangeQuerySchema>;

export const forceShiftActionSchema = z.object({
  shiftId: idSchema,
  adminReason: z.string().trim().min(1, "Give a reason").max(200),
});

export type ForceShiftAction = z.infer<typeof forceShiftActionSchema>;

/** Whose drawer the caller's payments go to. */
export const cashierShiftSchema = z.object({
  shiftId: idSchema,
  userId: idSchema,
  username: z.string(),
  fullName: z.string().nullable(),
  openedAt: z.string(),
  own: z.boolean(),
});

export type CashierShift = z.infer<typeof cashierShiftSchema>;
