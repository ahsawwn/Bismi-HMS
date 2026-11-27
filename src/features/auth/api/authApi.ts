import { z } from "zod";

import { restorePersistedSession, writeToken } from "@/shared/lib/session";
import { invokeCommand } from "@/shared/lib/tauri";
import {
  authStatusSchema,
  changePasswordSchema,
  loginResponseSchema,
  loginSchema,
  setupAdminSchema,
  type ChangePasswordInput,
  type LoginInput,
  type SetupAdminInput,
} from "../schemas/authSchema";

async function call(command: string, args?: Record<string, unknown>): Promise<unknown> {
  const result = await invokeCommand<unknown>(command, args);
  if (!result.ok) {
    if (result.error.code === "SESSION_EXPIRED") await writeToken(null);
    throw new Error(result.error.message);
  }
  return result.data;
}

let restoreStarted = false;

export async function getAuthStatus() {
  if (!restoreStarted) {
    restoreStarted = true;
    await restorePersistedSession();
  }
  return authStatusSchema.parse(await call("get_auth_status"));
}

export async function setupAdmin(input: SetupAdminInput) {
  const response = loginResponseSchema.parse(
    await call("setup_admin", { input: setupAdminSchema.parse(input) })
  );
  await writeToken(response.token);
  return response.user;
}

export async function login(input: LoginInput) {
  const response = loginResponseSchema.parse(
    await call("login", { input: loginSchema.parse(input) })
  );
  await writeToken(response.token);
  return response.user;
}

export async function logout(): Promise<boolean> {
  await writeToken(null);
  return z.boolean().parse(await call("logout"));
}

export async function changePassword(input: ChangePasswordInput): Promise<boolean> {
  const result = z.boolean().parse(
    await call("change_password", { input: changePasswordSchema.parse(input) })
  );
  await writeToken(null);
  return result;
}
