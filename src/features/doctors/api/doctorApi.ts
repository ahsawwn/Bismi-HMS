import { z } from "zod";

import { invokeCommand } from "@/shared/lib/tauri";
import {
  doctorSchema,
  type CreateDoctorInput,
  type Doctor,
  type UpdateDoctorInput,
} from "../schemas/doctorSchema";

async function call(command: string, args?: Record<string, unknown>): Promise<unknown> {
  const result = await invokeCommand<unknown>(command, args);
  if (!result.ok) throw new Error(result.error.message);
  return result.data;
}

export async function listDoctors(): Promise<Doctor[]> {
  return z.array(doctorSchema).parse(await call("list_doctors"));
}

export async function createDoctor(input: CreateDoctorInput): Promise<Doctor> {
  return doctorSchema.parse(await call("create_doctor", { input }));
}

export async function updateDoctor(id: number, input: UpdateDoctorInput): Promise<Doctor> {
  return doctorSchema.parse(await call("update_doctor", { id, input }));
}

export async function deactivateDoctor(id: number): Promise<Doctor> {
  return doctorSchema.parse(await call("deactivate_doctor", { id }));
}
