import { z } from "zod";

import { apiCall } from "@/shared/lib/api";
import { shiftSchema, type Shift } from "../schemas/shiftSchema";
import {
  activeShiftRowSchema,
  cashierShiftSchema,
  forceShiftActionSchema,
  shiftHistoryRowSchema,
  shiftRangeQuerySchema,
  type ActiveShiftRow,
  type CashierShift,
  type ForceShiftAction,
  type ShiftHistoryRow,
  type ShiftRangeQuery,
} from "../schemas/oversightSchema";

/** Own shift, or for an admin without one, the cashier's running shift. */
export function getCashierShift(): Promise<CashierShift | null> {
  return apiCall("GET", "/get_cashier_shift", undefined, cashierShiftSchema.nullable());
}

export function listActiveShifts(): Promise<ActiveShiftRow[]> {
  return apiCall("GET", "/list_active_shifts", undefined, z.array(activeShiftRowSchema));
}

export function listShiftsRange(query: ShiftRangeQuery): Promise<ShiftHistoryRow[]> {
  return apiCall(
    "POST",
    "/list_shifts_range",
    { input: shiftRangeQuerySchema.parse(query) },
    z.array(shiftHistoryRowSchema),
  );
}

export type ForceKind = "pause" | "resume" | "close";

/** Admin only, no OTP; the reason is written to the audit log. */
export function forceShift(kind: ForceKind, input: ForceShiftAction): Promise<Shift> {
  return apiCall(
    "POST",
    `/force_${kind}_shift`,
    { input: forceShiftActionSchema.parse(input) },
    shiftSchema,
  );
}
