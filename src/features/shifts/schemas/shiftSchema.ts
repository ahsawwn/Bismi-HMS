import { z } from "zod";

import {
  idSchema, isoDateSchema, moneyPaiseSchema, signedMoneyPaiseSchema,
} from "@/shared/schemas/primitives";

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
});

export type Shift = z.infer<typeof shiftSchema>;

/** Deliberately excludes cash fields; safe to send to every role. */
export const shiftContextSchema = shiftSchema.pick({
  id: true,
  shiftType: true,
  businessDate: true,
  openedAt: true,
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
  /** Reception-issued 6-digit code; the backend requires it for non-admins. */
  otpCode: z
    .string()
    .trim()
    .regex(/^\d{6}$/, "Enter the 6-digit code from reception")
    .nullable()
    .optional(),
});

export type CloseShiftInput = z.infer<typeof closeShiftSchema>;

/** Form variant: rupees as typed, and the code is required up front for non-admins. */
export function closeShiftFormSchema(needsOtp: boolean) {
  const form = closeShiftSchema.pick({ notes: true, otpCode: true }).extend({
    actualCashRupees: z
      .string()
      .refine((value) => value.trim() !== "" && Number(value) >= 0, "Enter the cash you counted"),
  });
  return form.superRefine((values, ctx) => {
    if (needsOtp && !values.otpCode) {
      ctx.addIssue({
        code: "custom",
        path: ["otpCode"],
        message: "Enter the 6-digit code from reception",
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
