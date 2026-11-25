import { z } from "zod";

import { invokeCommand } from "@/shared/lib/tauri";
import {
  createUserSchema,
  resetUserPasswordSchema,
  updateUserSchema,
  userSchema,
  type CreateUserInput,
  type ResetUserPasswordInput,
  type UpdateUserInput,
} from "../schemas/userSchema";

async function call(command: string, args?: Record<string, unknown>): Promise<unknown> {
  const result = await invokeCommand<unknown>(command, args);
  if (!result.ok) throw new Error(result.error.message);
  return result.data;
}

export async function listUsers() {
  return z.array(userSchema).parse(await call("list_users"));
}

export async function createUser(input: CreateUserInput) {
  return userSchema.parse(await call("create_user", { input: createUserSchema.parse(input) }));
}

export async function updateUser(id: number, input: UpdateUserInput) {
  return userSchema.parse(
    await call("update_user", { id, input: updateUserSchema.parse(input) })
  );
}

export async function deactivateUser(id: number) {
  return userSchema.parse(await call("deactivate_user", { id }));
}

export async function resetUserPassword(id: number, input: ResetUserPasswordInput) {
  const result = await invokeCommand<unknown>("reset_user_password", {
    id,
    input: resetUserPasswordSchema.parse(input),
  });
  if (!result.ok) throw new Error(result.error.message);
  return z.boolean().parse(result.data);
}
