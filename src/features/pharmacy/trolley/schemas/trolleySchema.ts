import { z } from "zod";

import { idSchema, isoDateSchema, quantitySchema } from "@/shared/schemas/primitives";

export const TROLLEY_FORMS = ["injection", "tablet", "syrup", "inhaler", "solution"] as const;
export const CONSUME_REASONS = ["emergency", "routine"] as const;

export const trolleyItemSchema = z.object({
  id: idSchema,
  name: z.string(),
  genericName: z.string().nullable(),
  form: z.string().nullable(),
  strength: z.string().nullable(),
  unit: z.string(),
  minQty: quantitySchema,
  maxQty: quantitySchema,
  active: z.boolean(),
  createdAt: z.string(),
  totalQty: quantitySchema,
  usableQty: quantitySchema,
  expiredQty: quantitySchema,
  lowestExpiry: isoDateSchema.nullable(),
  needsRestock: z.boolean(),
});
export type TrolleyItem = z.infer<typeof trolleyItemSchema>;

export const trolleyBatchSchema = z.object({
  id: idSchema,
  trolleyItemId: idSchema,
  itemName: z.string(),
  batchNo: z.string(),
  expiryOn: isoDateSchema,
  qty: quantitySchema,
  sourcePharmacyItemId: idSchema.nullable(),
  sourcePharmacyItemName: z.string().nullable(),
  sourcePharmacyBatchNo: z.string().nullable(),
  restockedAt: z.string(),
  disposedAt: z.string().nullable(),
  expired: z.boolean(),
  daysToExpiry: z.number().int(),
});
export type TrolleyBatch = z.infer<typeof trolleyBatchSchema>;

export const trolleyItemDetailSchema = z.object({
  item: trolleyItemSchema,
  batches: z.array(trolleyBatchSchema),
});

export const trolleyStatusSchema = z.object({
  itemCount: quantitySchema,
  lowCount: quantitySchema,
  emptyCount: quantitySchema,
  expiringCount: quantitySchema,
  criticalCount: quantitySchema,
  expiredCount: quantitySchema,
  warningDays: z.number().int().positive(),
  criticalDays: z.number().int().positive(),
});
export type TrolleyStatus = z.infer<typeof trolleyStatusSchema>;

export const trolleyActivitySchema = z.object({
  key: z.string(),
  action: z.enum(["restock", "consume", "dispose"]),
  at: z.string(),
  userName: z.string().nullable(),
  trolleyItemId: idSchema,
  itemName: z.string(),
  batchNo: z.string(),
  expiryOn: isoDateSchema,
  qty: z.number().int().positive(),
  visitId: idSchema.nullable(),
  patientName: z.string().nullable(),
  reason: z.string().nullable(),
  notes: z.string().nullable(),
  sourcePharmacyItemName: z.string().nullable(),
  sourcePharmacyBatchNo: z.string().nullable(),
});
export type TrolleyActivity = z.infer<typeof trolleyActivitySchema>;

export const trolleySourceSchema = z.object({
  id: idSchema,
  name: z.string(),
  strength: z.string().nullable(),
  unit: z.string(),
  stockQty: quantitySchema,
  batchNo: z.string().nullable(),
  expiryOn: isoDateSchema.nullable(),
});
export type TrolleySource = z.infer<typeof trolleySourceSchema>;

export const trolleyVisitOptionSchema = z.object({
  visitId: idSchema,
  patientName: z.string(),
  patientPhone: z.string().nullable(),
  createdAt: z.string(),
});
export type TrolleyVisitOption = z.infer<typeof trolleyVisitOptionSchema>;

export const consumeResultSchema = z.object({
  consumptionId: idSchema,
  visitChargeId: idSchema.nullable(),
  chargePaise: z.number().int().nonnegative().nullable(),
  item: trolleyItemSchema,
});

/** Optional text: forms store a blank field as null (see `blankToNull`). */
const optionalText = (max: number) => z.string().trim().max(max).nullable();

export const blankToNull = (value: unknown) =>
  typeof value === "string" && value.trim() ? value.trim() : null;

export const saveTrolleyItemSchema = z
  .object({
    name: z.string().trim().min(1, "Name is required").max(100),
    genericName: optionalText(100),
    form: z.enum(TROLLEY_FORMS).nullable(),
    strength: optionalText(50),
    unit: z.string().trim().min(1, "Unit is required").max(20),
    minQty: z.number().int().min(0).max(1000),
    maxQty: z.number().int().min(1, "Par level must be at least 1").max(1000),
    active: z.boolean(),
  })
  .refine((value) => value.minQty <= value.maxQty, {
    path: ["minQty"],
    message: "Minimum cannot be above the par level",
  });
export type SaveTrolleyItemInput = z.infer<typeof saveTrolleyItemSchema>;

export const restockSchema = z.object({
  trolleyItemId: idSchema,
  sourcePharmacyItemId: idSchema,
  qty: z.number().int().min(1, "At least 1").max(1000),
  batchNo: z.string().trim().min(1, "Batch number is required").max(50),
  expiryOn: isoDateSchema,
  notes: optionalText(300),
});
export type RestockInput = z.infer<typeof restockSchema>;

export const consumeSchema = z.object({
  trolleyStockId: idSchema,
  qty: z.number().int().min(1, "At least 1").max(1000),
  visitId: idSchema.nullable(),
  patientName: optionalText(100),
  reason: z.enum(CONSUME_REASONS),
  notes: optionalText(300),
});
export type ConsumeInput = z.infer<typeof consumeSchema>;

export const disposeSchema = z.object({
  trolleyStockId: idSchema,
  notes: z.string().trim().min(1, "Say why and how it was disposed").max(300),
});
export type DisposeInput = z.infer<typeof disposeSchema>;
