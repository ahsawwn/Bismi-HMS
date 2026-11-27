import { z } from "zod";

import { apiCall } from "@/shared/lib/api";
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

const itemsSchema = z.array(pharmacyItemSchema);
const movementsSchema = z.array(pharmacyMovementSchema);

export function listPharmacyItems(): Promise<PharmacyItem[]> {
  return apiCall("GET", "/list_pharmacy_items", undefined, itemsSchema);
}

export function pharmacyLowStockCount(): Promise<number> {
  return apiCall(
    "GET",
    "/pharmacy_low_stock_count",
    undefined,
    z.number().int().nonnegative(),
  );
}

export function createPharmacyItem(input: CreatePharmacyItemInput): Promise<PharmacyItem> {
  return apiCall(
    "POST",
    "/create_pharmacy_item",
    { input: createPharmacyItemSchema.parse(input) },
    pharmacyItemSchema,
  );
}

export function updatePharmacyItem(
  id: number,
  input: UpdatePharmacyItemInput,
): Promise<PharmacyItem> {
  return apiCall(
    "POST",
    "/update_pharmacy_item",
    { id, input: updatePharmacyItemSchema.parse(input) },
    pharmacyItemSchema,
  );
}

export function recordPharmacyMovement(
  input: CreatePharmacyMovementInput,
): Promise<PharmacyMovement> {
  return apiCall(
    "POST",
    "/record_pharmacy_movement",
    { input: createPharmacyMovementSchema.parse(input) },
    pharmacyMovementSchema,
  );
}

export function listPharmacyMovements(
  itemId?: number,
): Promise<PharmacyMovement[]> {
  return apiCall(
    "GET",
    "/list_pharmacy_movements",
    { itemId: itemId ?? null },
    movementsSchema,
  );
}
