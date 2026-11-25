import { z } from "zod";

import { idSchema, isoDateSchema, moneyPaiseSchema } from "@/shared/schemas/primitives";

export const shiftSchema = z.object({
  id: idSchema,
  shiftType: z.enum(["morning", "evening", "night"]),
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

export const openShiftSchema = z.object({
  shiftType: z.enum(["morning", "evening", "night"]),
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
