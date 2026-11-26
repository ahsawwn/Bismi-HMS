import { z } from "zod";

import { invokeCommand } from "@/shared/lib/tauri";
import {
  createPharmacyItemSchema,
  createPharmacyMovementSchema,
  pharmacyItemSchema,
  pharmacyMovementSchema,
  updatePharmacyItemSchema,
  type CreatePharmacyItemInput,
  type CreatePharmacyMovementInput,
  type PharmacyItem,
  type PharmacyMovement,
  type UpdatePharmacyItemInput,
} from "../schemas/pharmacySchema";

async function call(command: string, args?: Record<string, unknown>): Promise<unknown> {
  const result = await invokeCommand<unknown>(command, args);
  if (!result.ok) throw new Error(result.error.message);
  return result.data;
}

const itemsSchema = z.array(pharmacyItemSchema);
const movementsSchema = z.array(pharmacyMovementSchema);

export async function listPharmacyItems(): Promise<PharmacyItem[]> {
  return itemsSchema.parse(await call("list_pharmacy_items"));
}

export async function pharmacyLowStockCount(): Promise<number> {
  return z.number().int().nonnegative().parse(await call("pharmacy_low_stock_count"));
}

export async function createPharmacyItem(input: CreatePharmacyItemInput): Promise<PharmacyItem> {
  return pharmacyItemSchema.parse(
    await call("create_pharmacy_item", { input: createPharmacyItemSchema.parse(input) })
  );
}

export async function updatePharmacyItem(
  id: number,
  input: UpdatePharmacyItemInput
): Promise<PharmacyItem> {
  return pharmacyItemSchema.parse(
    await call("update_pharmacy_item", { id, input: updatePharmacyItemSchema.parse(input) })
  );
}

export async function recordPharmacyMovement(
  input: CreatePharmacyMovementInput
): Promise<PharmacyMovement> {
  return pharmacyMovementSchema.parse(
    await call("record_pharmacy_movement", { input: createPharmacyMovementSchema.parse(input) })
  );
}

export async function listPharmacyMovements(
  itemId?: number
): Promise<PharmacyMovement[]> {
  return movementsSchema.parse(
    await call("list_pharmacy_movements", { itemId: itemId ?? null })
  );
}
