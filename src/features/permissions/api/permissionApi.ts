import { z } from "zod";

import type { RoleProfile } from "@/features/auth/schemas/authSchema";
import { apiCall } from "@/shared/lib/api";
import {
  grantPermissionSchema,
  okSchema,
  permissionAuditEntrySchema,
  permissionCategorySchema,
  roleDefaultsSchema,
  userPermissionsSchema,
  type GrantPermissionInput,
  type PermissionAuditEntry,
  type PermissionAuditFilter,
  type PermissionCategory,
  type RoleDefaults,
  type UserPermissions,
} from "../schemas/permissionSchema";

export function listPermissions(): Promise<PermissionCategory[]> {
  return apiCall("GET", "/list_permissions", undefined, z.array(permissionCategorySchema));
}

export function getUserPermissions(userId: number): Promise<UserPermissions> {
  return apiCall("GET", "/get_user_permissions", { userId }, userPermissionsSchema);
}

export function listRoleDefaultPermissions(): Promise<RoleDefaults[]> {
  return apiCall("GET", "/list_role_default_permissions", undefined, z.array(roleDefaultsSchema));
}

export function listPermissionAudit(filter: PermissionAuditFilter): Promise<PermissionAuditEntry[]> {
  return apiCall("GET", "/list_permission_audit", { ...filter }, z.array(permissionAuditEntrySchema));
}

export function grantPermission(input: GrantPermissionInput): Promise<void> {
  return apiCall("POST", "/grant_permission", grantPermissionSchema.parse(input), okSchema);
}

export function revokeUserGrant(input: { userId: number; permissionName: string }): Promise<void> {
  return apiCall("POST", "/revoke_user_grant", input, okSchema);
}

export interface RoleDefaultChange {
  role: RoleProfile;
  permissionName: string;
  revoke: boolean;
}

export function changeRoleDefault({ role, permissionName, revoke }: RoleDefaultChange): Promise<void> {
  const command = revoke ? "/revoke_role_default" : "/restore_role_default";
  return apiCall("POST", command, { role, permissionName }, okSchema);
}
