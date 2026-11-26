import { z } from "zod";

import { invokeCommand } from "@/shared/lib/tauri";
import {
  staffSchema,
  type CreateStaffInput,
  type Staff,
  type UpdateStaffInput,
} from "../schemas/staffSchema";

export async function listStaff(): Promise<Staff[]> {
  const result = await invokeCommand<unknown>("list_staff");
  if (!result.ok) throw new Error(result.error.message);
  return z.array(staffSchema).parse(result.data);
}

export async function createStaff(input: CreateStaffInput): Promise<Staff> {
  const result = await invokeCommand<unknown>("create_staff", { input });
  if (!result.ok) throw new Error(result.error.message);
  return staffSchema.parse(result.data);
}

export async function updateStaff(id: number, input: UpdateStaffInput): Promise<Staff> {
  const result = await invokeCommand<unknown>("update_staff", { id, input });
  if (!result.ok) throw new Error(result.error.message);
  return staffSchema.parse(result.data);
}

export async function deactivateStaff(id: number): Promise<Staff> {
  const result = await invokeCommand<unknown>("deactivate_staff", { id });
  if (!result.ok) throw new Error(result.error.message);
  return staffSchema.parse(result.data);
}

export async function reactivateStaff(id: number): Promise<Staff> {
  const result = await invokeCommand<unknown>("reactivate_staff", { id });
  if (!result.ok) throw new Error(result.error.message);
  return staffSchema.parse(result.data);
}
