import { z } from "zod";

import { apiCall } from "@/shared/lib/api";
import {
  closeShiftSchema,
  openShiftSchema,
  shiftContextSchema,
  shiftSchema,
  type CloseShiftInput,
  type OpenShiftInput,
  type Shift,
  type ShiftContext,
} from "../schemas/shiftSchema";

const nullableShiftSchema = shiftSchema.nullable();

export function getCurrentShift(): Promise<ShiftContext | null> {
  return apiCall("GET", "/get_current_shift", undefined, shiftContextSchema.nullable());
}

export function getActiveShift(): Promise<Shift | null> {
  return apiCall("GET", "/get_active_shift", undefined, nullableShiftSchema);
}

export function openShift(input: OpenShiftInput): Promise<Shift> {
  return apiCall("POST", "/open_shift", { input: openShiftSchema.parse(input) }, shiftSchema);
}

export function closeShift(input: CloseShiftInput): Promise<Shift> {
  return apiCall("POST", "/close_shift", { input: closeShiftSchema.parse(input) }, shiftSchema);
}

export function listShifts(): Promise<Shift[]> {
  return apiCall("GET", "/list_shifts", undefined, z.array(shiftSchema));
}
