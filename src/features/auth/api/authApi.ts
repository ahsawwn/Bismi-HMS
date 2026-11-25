import { z } from "zod";

import { invokeCommand } from "@/shared/lib/tauri";
import {
  authStatusSchema,
  changePasswordSchema,
  loginSchema,
  sessionUserSchema,
  setupAdminSchema,
  type ChangePasswordInput,
  type LoginInput,
  type SetupAdminInput,
} from "../schemas/authSchema";

async function call(command: string, args?: Record<string, unknown>): Promise<unknown> {
  const result = await invokeCommand<unknown>(command, args);
  if (!result.ok) throw new Error(result.error.message);
  return result.data;
}

export async function getAuthStatus() {
  return authStatusSchema.parse(await call("get_auth_status"));
}

export async function setupAdmin(input: SetupAdminInput) {
  return sessionUserSchema.parse(
    await call("setup_admin", { input: setupAdminSchema.parse(input) })
  );
}

export async function login(input: LoginInput) {
  return sessionUserSchema.parse(await call("login", { input: loginSchema.parse(input) }));
}

export async function logout(): Promise<boolean> {
  const result = await invokeCommand<unknown>("logout");
  if (!result.ok) throw new Error(result.error.message);
  return z.boolean().parse(result.data);
}

export async function changePassword(input: ChangePasswordInput): Promise<boolean> {
  const result = await invokeCommand<unknown>("change_password", {
    input: changePasswordSchema.parse(input),
  });
  if (!result.ok) throw new Error(result.error.message);
  return z.boolean().parse(result.data);
}
