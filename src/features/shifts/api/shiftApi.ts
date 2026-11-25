import { z } from "zod";

import { invokeCommand } from "@/shared/lib/tauri";
import {
  closeShiftSchema,
  openShiftSchema,
  shiftSchema,
  type CloseShiftInput,
  type OpenShiftInput,
  type Shift,
} from "../schemas/shiftSchema";

async function call(command: string, args?: Record<string, unknown>): Promise<unknown> {
  const result = await invokeCommand<unknown>(command, args);
  if (!result.ok) throw new Error(result.error.message);
  return result.data;
}

export async function getActiveShift(): Promise<Shift | null> {
  const data = await call("get_active_shift");
  return data === null ? null : shiftSchema.parse(data);
}

export async function openShift(input: OpenShiftInput): Promise<Shift> {
  const payload = openShiftSchema.parse(input);
  return shiftSchema.parse(await call("open_shift", { input: payload }));
}

export async function closeShift(input: CloseShiftInput): Promise<Shift> {
  const payload = closeShiftSchema.parse(input);
  return shiftSchema.parse(await call("close_shift", { input: payload }));
}

export async function listShifts(): Promise<Shift[]> {
  return z.array(shiftSchema).parse(await call("list_shifts"));
}
