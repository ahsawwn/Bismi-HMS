import { z } from "zod";

import { invokeCommand } from "@/shared/lib/tauri";
import {
  createChargeSchema,
  createVisitSchema,
  setVisitStatusSchema,
  visitChargeSchema,
  visitDetailSchema,
  visitSchema,
  type CreateChargeInput,
  type CreateVisitInput,
  type SetVisitStatusInput,
} from "../schemas/visitSchema";

async function call(command: string, args?: Record<string, unknown>): Promise<unknown> {
  const result = await invokeCommand<unknown>(command, args);
  if (!result.ok) throw new Error(result.error.message);
  return result.data;
}

export async function listVisits(shiftId?: number) {
  const data = await call("list_visits", shiftId === undefined ? undefined : { shiftId });
  return z.array(visitSchema).parse(data);
}

export async function getVisit(id: number) {
  return visitDetailSchema.parse(await call("get_visit", { id }));
}

export async function createVisit(input: CreateVisitInput) {
  return visitSchema.parse(await call("create_visit", { input: createVisitSchema.parse(input) }));
}

export async function setVisitStatus(id: number, input: SetVisitStatusInput) {
  return visitSchema.parse(
    await call("set_visit_status", { id, input: setVisitStatusSchema.parse(input) })
  );
}

export async function addVisitCharge(input: CreateChargeInput) {
  return visitChargeSchema.parse(
    await call("add_visit_charge", { input: createChargeSchema.parse(input) })
  );
}

export async function deleteVisitCharge(id: number) {
  const result = await invokeCommand<unknown>("delete_visit_charge", { id });
  if (!result.ok) throw new Error(result.error.message);
  return z.boolean().parse(result.data);
}

export async function deleteVisit(id: number) {
  const result = await invokeCommand<unknown>("delete_visit", { id });
  if (!result.ok) throw new Error(result.error.message);
  return z.boolean().parse(result.data);
}
