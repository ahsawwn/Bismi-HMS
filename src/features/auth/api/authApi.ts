import { z } from "zod";

import { apiCall } from "@/shared/lib/api";
import { restorePersistedSession, writeToken } from "@/shared/lib/session";
import { writeCachedAuthStatus, writeCachedUser } from "../lib/cachedSession";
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
  const status = await apiCall("GET", "/auth/session", undefined, authStatusSchema);
  writeCachedAuthStatus(status);
  return status;
}

export async function setupAdmin(input: SetupAdminInput) {
  const response = await apiCall(
    "POST",
    "/auth/setup",
    { input: setupAdminSchema.parse(input) },
    loginResponseSchema,
  );
  await writeToken(response.token);
  writeCachedUser(response.user);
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
  writeCachedUser(response.user);
  return response.user;
}

export async function logout(): Promise<boolean> {
  const result = await apiCall("POST", "/auth/logout", {}, z.boolean());
  await writeToken(null);
  writeCachedUser(null);
  return result;
}

/**
 * The server ends every session of the user on a password change, so the new
 * password signs straight back in and the user lands on their dashboard.
 */
export async function changePasswordAndSignIn(
  input: ChangePasswordInput,
  username: string,
) {
  await changePassword(input);
  return login({ username, password: input.newPassword });
}

export async function changePassword(input: ChangePasswordInput): Promise<boolean> {
  const result = await apiCall(
    "POST",
    "/auth/change-password",
    { input: changePasswordSchema.parse(input) },
    z.boolean(),
  );
  await writeToken(null);
  writeCachedUser(null);
  return result;
}
