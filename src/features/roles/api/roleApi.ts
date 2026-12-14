import { z } from "zod";

import { apiCall } from "@/shared/lib/api";
import {
  createRoleSchema,
  roleCapabilityChangeSchema,
  roleDefinitionSchema,
  roleProfileInfoSchema,
  updateRoleSchema,
  type CreateRoleInput,
  type RoleCapabilityChange,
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

export function listRoleCapabilityChanges(): Promise<RoleCapabilityChange[]> {
  return apiCall(
    "GET",
    "/list_role_capability_changes",
    undefined,
    z.array(roleCapabilityChangeSchema),
  );
}

export function undoRoleCapabilityChange(): Promise<RoleDefinition> {
  return apiCall("POST", "/undo_role_capability_change", undefined, roleDefinitionSchema);
}
