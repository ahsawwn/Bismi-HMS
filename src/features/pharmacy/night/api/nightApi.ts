import { z } from "zod";

import { reportPathSchema, type DateRangeInput } from "@/features/reports/schemas/reportSchema";
import { apiCall } from "@/shared/lib/api";
import {
  cycleDetailSchema,
  cycleOutcomeSchema,
  discardSchema,
  discrepancyLineSchema,
  dispenseResultSchema,
  dispenseSchema,
  nightBatchSchema,
  nightCandidateSchema,
  nightCycleSchema,
  nightItemSchema,
  nightStatusSchema,
  nightStockSchema,
  saveNightItemSchema,
  type DiscardInput,
  type DispenseInput,
  type SaveNightItemInput,
} from "../schemas/nightSchema";

export const getNightStatus = () =>
  apiCall("GET", "/night_pharmacy_status", undefined, nightStatusSchema);

export const listNightStock = () => apiCall("GET", "/list_night_stock", undefined, nightStockSchema);

export const listNightItems = () =>
  apiCall("GET", "/list_night_items", undefined, z.array(nightItemSchema));

export const listNightCandidates = () =>
  apiCall("GET", "/list_night_candidates", undefined, z.array(nightCandidateSchema));

export const listNightCycles = (from: string, to: string) =>
  apiCall("GET", "/list_night_cycles", { from, to }, z.array(nightCycleSchema));

export const getNightCycle = (id: number) =>
  apiCall("GET", "/get_night_cycle", { id }, cycleDetailSchema);

export const listNightDiscrepancies = (from: string, to: string) =>
  apiCall("GET", "/night_pharmacy_discrepancies", { from, to }, z.array(discrepancyLineSchema));

export type CycleAction = "open" | "close" | "force_open" | "force_close";

const CYCLE_COMMANDS: Record<CycleAction, string> = {
  open: "/open_night_cycle",
  close: "/close_night_cycle",
  force_open: "/force_open_night_cycle",
  force_close: "/force_close_night_cycle",
};

export const runCycleAction = (action: CycleAction, notes: string | null) =>
  apiCall("POST", CYCLE_COMMANDS[action], { notes }, cycleOutcomeSchema);

export const dispenseNight = (input: DispenseInput) =>
  apiCall("POST", "/dispense_night", { input: dispenseSchema.parse(input) }, dispenseResultSchema);

export const discardNightStock = (input: DiscardInput) =>
  apiCall("POST", "/discard_night_stock", { input: discardSchema.parse(input) }, nightBatchSchema);

export const saveNightItem = (id: number | undefined, input: SaveNightItemInput) => {
  const body = { input: saveNightItemSchema.parse(input) };
  return id
    ? apiCall("POST", "/update_night_item", { id, ...body }, nightItemSchema)
    : apiCall("POST", "/create_night_item", body, nightItemSchema);
};

export const importNightItems = (pharmacyItemIds: number[]) =>
  apiCall("POST", "/import_night_items", { pharmacyItemIds }, z.number().int().nonnegative());

export const generateNightReport = (range: DateRangeInput) =>
  apiCall("POST", "/generate_night_pharmacy_report", { input: range }, reportPathSchema);
