import { z } from "zod";

import {
  idSchema, isoDateSchema, moneyPaiseSchema, signedMoneyPaiseSchema,
} from "@/shared/schemas/primitives";
import { shiftStatusSchema } from "./shiftSessionSchema";

export * from "./shiftSessionSchema";

/** Stable shift key. Labels are configurable, so the code is never an enum. */
export const shiftCodeSchema = z
  .string()
  .regex(/^[a-z0-9][a-z0-9_-]{0,39}$/, "Use 1-40 lowercase letters, digits, '_' or '-'");

export const shiftSchema = z.object({
  id: idSchema,
  shiftType: shiftCodeSchema,
  businessDate: isoDateSchema,
  openedAt: z.string(),
  openedBy: z.string().nullable(),
  openingCashPaise: moneyPaiseSchema,
  closedAt: z.string().nullable(),
  closedBy: z.string().nullable(),
  // Cash refunds can exceed what the drawer held.
  closingCashExpectedPaise: signedMoneyPaiseSchema.nullable(),
  closingCashActualPaise: moneyPaiseSchema.nullable(),
  notes: z.string().nullable(),
  userId: idSchema.nullable(),
  status: shiftStatusSchema,
  pausedAt: z.string().nullable(),
  pauseReason: z.string().nullable(),
  pausedBy: z.string().nullable(),
  scheduledStartTime: z.string().nullable(),
  lateMinutes: z.number().int().min(0),
  totalWorkedMinutes: z.number().int().min(0),
  closeReason: z.string().nullable(),
});

export type Shift = z.infer<typeof shiftSchema>;

/**
 * Deliberately excludes cash fields; safe to send to every role. Shift holders
 * get their own shift (`own`); clinical roles the newest open one.
 */
export const shiftContextSchema = shiftSchema
  .pick({
    id: true,
    shiftType: true,
    businessDate: true,
    openedAt: true,
    pausedAt: true,
    pauseReason: true,
    pausedBy: true,
    lateMinutes: true,
  })
  .extend({
    status: z.enum(["open", "paused"]),
    /** Server-derived (`shift_service::state_of`), same predicate as open_shift. */
    state: z.enum(["active", "paused", "orphaned"]),
    own: z.boolean(),
    workedMinutes: z.number().int().min(0),
    pauseCount: z.number().int().min(0),
  });

export type ShiftContext = z.infer<typeof shiftContextSchema>;

export const openShiftSchema = z.object({
  shiftType: shiftCodeSchema,
  businessDate: isoDateSchema,
  openedBy: z.string().nullable(),
  openingCashPaise: moneyPaiseSchema,
});

export type OpenShiftInput = z.infer<typeof openShiftSchema>;

export const closeShiftSchema = z.object({
  shiftId: idSchema,
  actualCashPaise: moneyPaiseSchema,
  notes: z.string().nullable(),
  /** Reception-issued 6-digit OTP: only while QR attendance is off or its OTP fallback is on. */
  otpCode: z
    .string()
    .trim()
    .regex(/^\d{6}$/, "Enter the 6-digit code from reception")
    .nullable()
    .optional(),
  /** The attendance station's 6-digit code; required for non-admins while QR attendance is on. */
  qrCode: z
    .string()
    .trim()
    .regex(/^\d{6}$/, "Enter the 6-digit code shown under the QR at reception")
    .nullable()
    .optional(),
});

export type CloseShiftInput = z.infer<typeof closeShiftSchema>;

/** How a non-admin proves they are at reception when closing. */
export type CloseProof = "qr" | "otp" | null;

/** Form variant: rupees as typed, and the proof is required up front for non-admins. */
export function closeShiftFormSchema(proof: CloseProof) {
  const form = closeShiftSchema.pick({ notes: true, otpCode: true, qrCode: true }).extend({
    actualCashRupees: z
      .string()
      .refine((value) => value.trim() !== "" && Number(value) >= 0, "Enter the cash you counted"),
  });
  return form.superRefine((values, ctx) => {
    if (proof === "otp" && !values.otpCode) {
      ctx.addIssue({ code: "custom", path: ["otpCode"], message: "Enter the 6-digit code from reception" });
    }
    if (proof === "qr" && !values.qrCode) {
      ctx.addIssue({
        code: "custom",
        path: ["qrCode"],
        message: "Enter the 6-digit code shown under the QR at reception",
      });
    }
  });
}

export type CloseShiftFormValues = z.infer<ReturnType<typeof closeShiftFormSchema>>;

export const shiftDefinitionSchema = z.object({
  id: idSchema,
  code: shiftCodeSchema,
  label: z.string().min(1).max(50),
  active: z.boolean(),
  sortOrder: z.number().int().min(0).max(10_000),
});

export type ShiftDefinition = z.infer<typeof shiftDefinitionSchema>;

export const createShiftDefinitionSchema = shiftDefinitionSchema.pick({
  code: true,
  label: true,
  sortOrder: true,
});

export type CreateShiftDefinitionInput = z.infer<typeof createShiftDefinitionSchema>;

export const updateShiftDefinitionSchema = shiftDefinitionSchema.pick({
  label: true,
  active: true,
  sortOrder: true,
});

export type UpdateShiftDefinitionInput = z.infer<typeof updateShiftDefinitionSchema>;
