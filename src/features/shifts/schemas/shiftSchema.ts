import { z } from "zod";

import { idSchema, isoDateSchema, moneyPaiseSchema } from "@/shared/schemas/primitives";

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
  closingCashExpectedPaise: moneyPaiseSchema.nullable(),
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
});

export type CloseShiftInput = z.infer<typeof closeShiftSchema>;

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
