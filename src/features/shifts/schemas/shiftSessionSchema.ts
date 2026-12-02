import { z } from "zod";

import { idSchema, isoDateSchema } from "@/shared/schemas/primitives";

/** open | paused | closed | abandoned (closed by the 12-hour sweep). */
export const shiftStatusSchema = z.enum(["open", "paused", "closed", "abandoned"]);

export const PAUSE_REASONS = [
  { value: "break", label: "Break" },
  { value: "emergency", label: "Emergency" },
  { value: "leaving-premises", label: "Leaving premises" },
  { value: "other", label: "Other" },
] as const;

export const pauseShiftSchema = z
  .object({
    shiftId: idSchema,
    reason: z.enum(["break", "emergency", "leaving-premises", "other"]),
    notes: z.string().trim().max(300).nullable(),
  })
  .superRefine((value, ctx) => {
    if (value.reason === "other" && !value.notes) {
      ctx.addIssue({ code: "custom", path: ["notes"], message: "Say why you are pausing" });
    }
  });

export type PauseShiftInput = z.infer<typeof pauseShiftSchema>;

/** One shift with worked and late minutes (attendance, shift history). */
export const shiftWorkRowSchema = z.object({
  shiftId: idSchema,
  userId: idSchema.nullable(),
  username: z.string().nullable(),
  fullName: z.string().nullable(),
  shiftType: z.string(),
  businessDate: isoDateSchema,
  openedAt: z.string(),
  closedAt: z.string().nullable(),
  status: shiftStatusSchema,
  closeReason: z.string().nullable(),
  workedMinutes: z.number().int().min(0),
  lateMinutes: z.number().int().min(0),
  scheduledStartTime: z.string().nullable(),
  sessionCount: z.number().int().min(0),
  pauseCount: z.number().int().min(0),
});

export type ShiftWorkRow = z.infer<typeof shiftWorkRowSchema>;

export const shiftWorkQuerySchema = z.object({
  from: isoDateSchema,
  to: isoDateSchema,
  userId: idSchema.nullable().optional(),
});

export type ShiftWorkQuery = z.infer<typeof shiftWorkQuerySchema>;
