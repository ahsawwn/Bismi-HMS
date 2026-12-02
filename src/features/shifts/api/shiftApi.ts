import { z } from "zod";

import { apiCall } from "@/shared/lib/api";
import {
  closeShiftSchema,
  createShiftDefinitionSchema,
  openShiftSchema,
  pauseShiftSchema,
  shiftContextSchema,
  shiftWorkQuerySchema,
  shiftWorkRowSchema,
  shiftDefinitionSchema,
  shiftSchema,
  updateShiftDefinitionSchema,
  type CloseShiftInput,
  type CreateShiftDefinitionInput,
  type OpenShiftInput,
  type PauseShiftInput,
  type ShiftWorkQuery,
  type ShiftWorkRow,
  type Shift,
  type ShiftContext,
  type ShiftDefinition,
  type UpdateShiftDefinitionInput,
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

/** No OTP: the owner pauses their own shift; an admin may pause anyone's. */
export function pauseShift(input: PauseShiftInput): Promise<Shift> {
  return apiCall("POST", "/pause_shift", { input: pauseShiftSchema.parse(input) }, shiftSchema);
}

export function resumeShift(shiftId: number): Promise<Shift> {
  return apiCall("POST", "/resume_shift", { input: { shiftId } }, shiftSchema);
}

/** Admins see everyone; everyone else only their own shifts. */
export function listShiftWork(query: ShiftWorkQuery): Promise<ShiftWorkRow[]> {
  return apiCall(
    "POST",
    "/list_shift_work",
    { input: shiftWorkQuerySchema.parse(query) },
    z.array(shiftWorkRowSchema),
  );
}

export function listShifts(): Promise<Shift[]> {
  return apiCall("GET", "/list_shifts", undefined, z.array(shiftSchema));
}

export function deleteShift(id: number): Promise<boolean> {
  return apiCall("POST", "/delete_shift", { id }, z.boolean());
}

export function listShiftDefinitions(): Promise<ShiftDefinition[]> {
  return apiCall("GET", "/list_shift_definitions", undefined, z.array(shiftDefinitionSchema));
}

export function createShiftDefinition(
  input: CreateShiftDefinitionInput
): Promise<ShiftDefinition> {
  return apiCall(
    "POST",
    "/create_shift_definition",
    { input: createShiftDefinitionSchema.parse(input) },
    shiftDefinitionSchema
  );
}

export function updateShiftDefinition(
  id: number,
  input: UpdateShiftDefinitionInput
): Promise<ShiftDefinition> {
  return apiCall(
    "POST",
    "/update_shift_definition",
    { id, input: updateShiftDefinitionSchema.parse(input) },
    shiftDefinitionSchema
  );
}

export function deleteShiftDefinition(id: number): Promise<boolean> {
  return apiCall("POST", "/delete_shift_definition", { id }, z.boolean());
}
