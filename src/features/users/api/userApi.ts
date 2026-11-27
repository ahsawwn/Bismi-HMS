import { z } from "zod";

import { apiCall } from "@/shared/lib/api";
import {
  createUserSchema,
  resetUserPasswordSchema,
  updateUserSchema,
  userSchema,
  type CreateUserInput,
  type ResetUserPasswordInput,
  type UpdateUserInput,
} from "../schemas/userSchema";

export function listUsers() {
  return apiCall("GET", "/list_users", undefined, z.array(userSchema));
}

export function createUser(input: CreateUserInput) {
  return apiCall(
    "POST",
    "/create_user",
    { input: createUserSchema.parse(input) },
    userSchema,
  );
}

export function updateUser(id: number, input: UpdateUserInput) {
  return apiCall(
    "POST",
    "/update_user",
    { id, input: updateUserSchema.parse(input) },
    userSchema,
  );
}

export function deactivateUser(id: number) {
  return apiCall("POST", "/deactivate_user", { id }, userSchema);
}

export function resetUserPassword(id: number, input: ResetUserPasswordInput) {
  return apiCall(
    "POST",
    "/reset_user_password",
    { id, input: resetUserPasswordSchema.parse(input) },
    z.boolean(),
  );
}
