import { z } from "zod";

import { idSchema, isoDateSchema, moneyPaiseSchema, quantitySchema } from "@/shared/schemas/primitives";

/** Night stamps are local `YYYY-MM-DD HH:MM:SS`. */
const stampSchema = z.string();

export const nightItemSchema = z.object({
  id: idSchema,
  pharmacyItemId: idSchema,
  pharmacyItemName: z.string(),
  mainStockQty: z.number().int(),
  mainBatchNo: z.string().nullable(),
  mainExpiryOn: z.string().nullable(),
  name: z.string(),
  genericName: z.string().nullable(),
  form: z.string().nullable(),
  strength: z.string().nullable(),
  unit: z.string(),
  reorderPar: quantitySchema,
  maxPar: quantitySchema,
  salePricePaise: moneyPaiseSchema,
  active: z.boolean(),
  receivedQty: quantitySchema,
  onHand: z.number().int(),
  expiredQty: quantitySchema,
});
export type NightItem = z.infer<typeof nightItemSchema>;

export const nightBatchSchema = z.object({
  id: idSchema,
  cycleId: idSchema,
  nightItemId: idSchema,
  itemName: z.string(),
  batchNo: z.string(),
  expiryOn: isoDateSchema,
  qtyReceived: quantitySchema,
  qtyRemaining: quantitySchema,
  returnedQty: quantitySchema,
  discardedQty: quantitySchema,
  sourcePharmacyItemId: idSchema.nullable(),
  receivedAt: stampSchema,
  expired: z.boolean(),
});
export type NightBatch = z.infer<typeof nightBatchSchema>;

export const nightStockSchema = z.object({
  cycleId: idSchema.nullable(),
  items: z.array(nightItemSchema),
  batches: z.array(nightBatchSchema),
});
export type NightStock = z.infer<typeof nightStockSchema>;

export const nightCycleSchema = z.object({
  id: idSchema,
  businessDate: isoDateSchema,
  openedAt: stampSchema,
  openedByName: z.string().nullable(),
  openedForced: z.boolean(),
  closedAt: stampSchema.nullable(),
  closedByName: z.string().nullable(),
  closedForced: z.boolean(),
  status: z.enum(["open", "closed", "abandoned"]),
  totalRestockPaise: moneyPaiseSchema,
  totalDispensedPaise: moneyPaiseSchema,
  totalReturnedPaise: moneyPaiseSchema,
  totalDiscardedPaise: moneyPaiseSchema,
  notes: z.string().nullable(),
  restockedItems: quantitySchema,
  gapQty: z.number().int(),
});
export type NightCycle = z.infer<typeof nightCycleSchema>;

export const cycleOutcomeSchema = z.object({
  cycle: nightCycleSchema,
  warnings: z.array(z.string()),
});
export type CycleOutcome = z.infer<typeof cycleOutcomeSchema>;

export const nightStatusSchema = z.object({
  now: stampSchema,
  cycle: nightCycleSchema.nullable(),
  lastClosed: nightCycleSchema.nullable(),
  openTime: z.string(),
  closeTime: z.string(),
  autoOpenEnabled: z.boolean(),
  autoCloseEnabled: z.boolean(),
  inNightWindow: z.boolean(),
  canOpenNow: z.boolean(),
  canCloseNow: z.boolean(),
  nextOpenAt: stampSchema,
  nextCloseAt: stampSchema.nullable(),
  autoOpenMissed: z.boolean(),
  ranTonight: z.boolean(),
});
export type NightStatus = z.infer<typeof nightStatusSchema>;

export const nightMovementSchema = z.object({
  id: idSchema,
  cycleId: idSchema,
  kind: z.enum(["restock", "dispense", "return", "discard"]),
  nightItemId: idSchema,
  itemName: z.string(),
  batchNo: z.string().nullable(),
  expiryOn: z.string().nullable(),
  qty: z.number().int().positive(),
  unitPricePaise: moneyPaiseSchema,
  totalPaise: moneyPaiseSchema,
  visitId: idSchema.nullable(),
  patientName: z.string().nullable(),
  paymentMethod: z.string().nullable(),
  notes: z.string().nullable(),
  createdAt: stampSchema,
  userName: z.string().nullable(),
});
export type NightMovement = z.infer<typeof nightMovementSchema>;

export const discrepancyLineSchema = z.object({
  cycleId: idSchema,
  businessDate: isoDateSchema,
  nightItemId: idSchema,
  itemName: z.string(),
  received: quantitySchema,
  dispensed: quantitySchema,
  discarded: quantitySchema,
  returned: quantitySchema,
  onHand: quantitySchema,
  gap: z.number().int(),
});
export type DiscrepancyLine = z.infer<typeof discrepancyLineSchema>;

export const cycleDetailSchema = z.object({
  cycle: nightCycleSchema,
  movements: z.array(nightMovementSchema),
  lines: z.array(discrepancyLineSchema),
});

export const nightCandidateSchema = z.object({
  pharmacyItemId: idSchema,
  name: z.string(),
  form: z.string().nullable(),
  strength: z.string().nullable(),
  unit: z.string(),
  stockQty: z.number().int(),
  salePricePaise: moneyPaiseSchema,
  sold30d: z.number().int(),
});
export type NightCandidate = z.infer<typeof nightCandidateSchema>;

export const dispenseResultSchema = z.object({
  cycleId: idSchema,
  movementIds: z.array(idSchema),
  totalPaise: moneyPaiseSchema,
  visitChargeIds: z.array(idSchema),
  incomeId: idSchema.nullable(),
});

const optionalText = (max: number) => z.string().trim().max(max).nullable();

export const blankToNull = (value: unknown) =>
  typeof value === "string" && value.trim() ? value.trim() : null;

export const WALK_IN_METHODS = ["cash", "bank", "online"] as const;

export const dispenseSchema = z.object({
  items: z
    .array(
      z.object({
        nightItemId: idSchema,
        qty: z.number().int().min(1, "At least 1").max(1000),
        nightStockId: idSchema.nullable(),
      }),
    )
    .min(1)
    .max(20),
  visitId: idSchema.nullable(),
  patientName: optionalText(100),
  paymentMethod: z.string().nullable(),
  notes: optionalText(300),
});
export type DispenseInput = z.infer<typeof dispenseSchema>;

export const discardSchema = z.object({
  nightStockId: idSchema,
  notes: z.string().trim().min(1, "Say why the batch is disposed").max(300),
});
export type DiscardInput = z.infer<typeof discardSchema>;

export const saveNightItemSchema = z
  .object({
    pharmacyItemId: idSchema,
    name: z.string().trim().min(1, "Name is required").max(100),
    genericName: optionalText(100),
    form: optionalText(30),
    strength: optionalText(30),
    unit: z.string().trim().min(1, "Unit is required").max(20),
    reorderPar: z.number().int().min(0).max(1000),
    maxPar: z.number().int().min(1, "At least 1").max(1000),
    salePricePaise: moneyPaiseSchema,
    active: z.boolean(),
  })
  .refine((value) => value.reorderPar <= value.maxPar, {
    path: ["reorderPar"],
    message: "Night par cannot be above the maximum",
  });
export type SaveNightItemInput = z.infer<typeof saveNightItemSchema>;
