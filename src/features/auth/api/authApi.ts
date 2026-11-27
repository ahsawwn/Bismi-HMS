import { z } from "zod";

import { apiCall } from "@/shared/lib/api";
import { restorePersistedSession, writeToken } from "@/shared/lib/session";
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

let restoreStarted = false;

export async function getAuthStatus() {
  if (!restoreStarted) {
    restoreStarted = true;
    await restorePersistedSession();
  }
  return apiCall("GET", "/auth/status", undefined, authStatusSchema);
}

export async function setupAdmin(input: SetupAdminInput) {
  const response = await apiCall(
    "POST",
    "/auth/setup",
    { input: setupAdminSchema.parse(input) },
    loginResponseSchema,
  );
  await writeToken(response.token);
  return response.user;
}

export async function login(input: LoginInput) {
  const response = await apiCall(
    "POST",
    "/auth/login",
    { input: loginSchema.parse(input) },
    loginResponseSchema,
  );
  await writeToken(response.token);
  return response.user;
}

export async function logout(): Promise<boolean> {
  const result = await apiCall("POST", "/auth/logout", {}, z.boolean());
  await writeToken(null);
  return result;
}

export async function changePassword(input: ChangePasswordInput): Promise<boolean> {
  const result = await apiCall(
    "POST",
    "/auth/change-password",
    { input: changePasswordSchema.parse(input) },
    z.boolean(),
  );
  await writeToken(null);
  return result;
}
