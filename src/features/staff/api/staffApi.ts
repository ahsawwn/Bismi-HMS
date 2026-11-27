import { z } from "zod";

import { apiCall } from "@/shared/lib/api";
import {
  staffSchema,
  type CreateStaffInput,
  type Staff,
  type UpdateStaffInput,
} from "../schemas/staffSchema";

export function listStaff(): Promise<Staff[]> {
  return apiCall("GET", "/list_staff", undefined, z.array(staffSchema));
}

export function createStaff(input: CreateStaffInput): Promise<Staff> {
  return apiCall("POST", "/create_staff", { input }, staffSchema);
}

export function updateStaff(id: number, input: UpdateStaffInput): Promise<Staff> {
  return apiCall("POST", "/update_staff", { id, input }, staffSchema);
}

export function deactivateStaff(id: number): Promise<Staff> {
  return apiCall("POST", "/deactivate_staff", { id }, staffSchema);
}

export function reactivateStaff(id: number): Promise<Staff> {
  return apiCall("POST", "/reactivate_staff", { id }, staffSchema);
}
