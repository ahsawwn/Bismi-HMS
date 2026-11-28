import { z } from "zod";

import { apiCall } from "@/shared/lib/api";
import {
  createRoleSchema,
  roleDefinitionSchema,
  roleProfileInfoSchema,
  updateRoleSchema,
  type CreateRoleInput,
  type RoleDefinition,
  type RoleProfileInfo,
  type UpdateRoleInput,
} from "../schemas/roleSchema";

export function listRoles(): Promise<RoleDefinition[]> {
  return apiCall("GET", "/list_roles", undefined, z.array(roleDefinitionSchema));
}

export function listRoleProfiles(): Promise<RoleProfileInfo[]> {
  return apiCall("GET", "/list_role_profiles", undefined, z.array(roleProfileInfoSchema));
}

export function createRole(input: CreateRoleInput): Promise<RoleDefinition> {
  return apiCall(
    "POST",
    "/create_role",
    { input: createRoleSchema.parse(input) },
    roleDefinitionSchema,
  );
}

export function updateRole(code: string, input: UpdateRoleInput): Promise<RoleDefinition> {
  return apiCall(
    "POST",
    "/update_role",
    { code, input: updateRoleSchema.parse(input) },
    roleDefinitionSchema,
  );
}
