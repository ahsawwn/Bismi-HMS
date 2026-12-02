import { z } from "zod";

import { apiCall } from "@/shared/lib/api";
import {
  consumeResultSchema,
  consumeSchema,
  disposeSchema,
  restockSchema,
  saveTrolleyItemSchema,
  trolleyActivitySchema,
  trolleyBatchSchema,
  trolleyItemDetailSchema,
  trolleyItemSchema,
  trolleySourceSchema,
  trolleyStatusSchema,
  trolleyVisitOptionSchema,
  type ConsumeInput,
  type DisposeInput,
  type RestockInput,
  type SaveTrolleyItemInput,
} from "../schemas/trolleySchema";

export const listTrolleyItems = () =>
  apiCall("GET", "/list_trolley_items", undefined, z.array(trolleyItemSchema));

export const getTrolleyItem = (id: number) =>
  apiCall("GET", "/get_trolley_item", { id }, trolleyItemDetailSchema);

export const getTrolleyStatus = () =>
  apiCall("GET", "/trolley_status", undefined, trolleyStatusSchema);

export const listTrolleyExpiring = () =>
  apiCall("GET", "/trolley_expiring_soon", undefined, z.array(trolleyBatchSchema));

export const listTrolleyActivity = (filter: {
  dateFrom?: string | null;
  dateTo?: string | null;
  limit?: number;
}) =>
  apiCall(
    "GET",
    "/trolley_activity",
    { dateFrom: filter.dateFrom ?? null, dateTo: filter.dateTo ?? null, limit: filter.limit ?? null },
    z.array(trolleyActivitySchema),
  );

export const listTrolleySources = () =>
  apiCall("GET", "/list_trolley_sources", undefined, z.array(trolleySourceSchema));

export const listTrolleyVisitOptions = () =>
  apiCall("GET", "/list_trolley_visit_options", undefined, z.array(trolleyVisitOptionSchema));

export const createTrolleyItem = (input: SaveTrolleyItemInput) =>
  apiCall(
    "POST",
    "/create_trolley_item",
    { input: saveTrolleyItemSchema.parse(input) },
    trolleyItemSchema,
  );

export const updateTrolleyItem = (id: number, input: SaveTrolleyItemInput) =>
  apiCall(
    "POST",
    "/update_trolley_item",
    { id, input: saveTrolleyItemSchema.parse(input) },
    trolleyItemSchema,
  );

export const restockTrolley = (input: RestockInput) =>
  apiCall("POST", "/restock_trolley", { input: restockSchema.parse(input) }, trolleyItemSchema);

export const consumeFromTrolley = (input: ConsumeInput) =>
  apiCall(
    "POST",
    "/consume_from_trolley",
    { input: consumeSchema.parse(input) },
    consumeResultSchema,
  );

export const disposeTrolleyStock = (input: DisposeInput) =>
  apiCall(
    "POST",
    "/dispose_trolley_stock",
    { input: disposeSchema.parse(input) },
    trolleyItemSchema,
  );

export const seedTrolleyItems = () =>
  apiCall("POST", "/seed_trolley_items", undefined, z.number().int().nonnegative());
