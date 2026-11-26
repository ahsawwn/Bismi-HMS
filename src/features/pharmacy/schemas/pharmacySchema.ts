import { z } from "zod";

import {
  idSchema,
  isoDateSchema,
  moneyPaiseSchema,
  quantitySchema,
} from "@/shared/schemas/primitives";

export const MOVEMENT_KINDS = ["purchase", "sale", "adjustment", "return"] as const;

export const pharmacyItemSchema = z.object({
  id: idSchema,
  name: z.string().min(1).max(100),
  form: z.string().max(100).nullable(),
  strength: z.string().max(100).nullable(),
  unit: z.string().min(1).max(20),
  stockQty: z.number().int(),
  reorderLevel: quantitySchema,
  purchasePricePaise: moneyPaiseSchema,
  salePricePaise: moneyPaiseSchema,
  batchNo: z.string().max(100).nullable(),
  expiryOn: isoDateSchema.nullable(),
  active: z.boolean(),
  createdAt: z.string(),
});

export type PharmacyItem = z.infer<typeof pharmacyItemSchema>;

const itemFields = {
  name: z.string().min(1).max(100),
  form: z.string().max(100).nullable(),
  strength: z.string().max(100).nullable(),
  unit: z.string().min(1).max(20),
  reorderLevel: quantitySchema,
  purchasePricePaise: moneyPaiseSchema,
  salePricePaise: moneyPaiseSchema,
  batchNo: z.string().max(100).nullable(),
  expiryOn: isoDateSchema.nullable(),
};

export const createPharmacyItemSchema = z.object({
  ...itemFields,
  openingStock: quantitySchema,
});

export const updatePharmacyItemSchema = z.object({
  ...itemFields,
  active: z.boolean(),
});

export type CreatePharmacyItemInput = z.infer<typeof createPharmacyItemSchema>;
export type UpdatePharmacyItemInput = z.infer<typeof updatePharmacyItemSchema>;

export const pharmacyMovementSchema = z.object({
  id: idSchema,
  itemId: idSchema,
  itemName: z.string(),
  kind: z.enum(MOVEMENT_KINDS),
  qtyChange: z.number().int().refine((value) => value !== 0, "Quantity cannot be zero"),
  unitPricePaise: moneyPaiseSchema,
  totalPaise: moneyPaiseSchema,
  visitId: idSchema.nullable(),
  supplier: z.string().nullable(),
  reason: z.string().nullable(),
  createdAt: z.string(),
});

export type PharmacyMovement = z.infer<typeof pharmacyMovementSchema>;

export const createPharmacyMovementSchema = z.object({
  itemId: idSchema,
  kind: z.enum(MOVEMENT_KINDS),
  qtyChange: z.number().int().refine((value) => value !== 0, "Quantity cannot be zero"),
  unitPricePaise: moneyPaiseSchema,
  visitId: idSchema.nullable(),
  supplier: z.string().max(100).nullable(),
  reason: z.string().max(300).nullable(),
});

export type CreatePharmacyMovementInput = z.infer<typeof createPharmacyMovementSchema>;
