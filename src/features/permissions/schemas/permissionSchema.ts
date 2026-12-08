import { z } from "zod";

import { roleProfileSchema } from "@/features/auth/schemas/authSchema";
import { idSchema } from "@/shared/schemas/primitives";

export const permissionSchema = z.object({
  id: idSchema,
  name: z.string().min(1),
  displayName: z.string().min(1),
  description: z.string().nullable(),
  category: z.string().min(1),
  sensitive: z.boolean(),
});
export type Permission = z.infer<typeof permissionSchema>;

export const permissionCategorySchema = z.object({
  category: z.string(),
  permissions: z.array(permissionSchema),
});
export type PermissionCategory = z.infer<typeof permissionCategorySchema>;

export const userGrantSchema = z.object({
  permission: z.string(),
  displayName: z.string(),
  category: z.string(),
  grantedBy: z.string().nullable(),
  grantedAt: z.string(),
  notes: z.string().nullable(),
});
export type UserGrant = z.infer<typeof userGrantSchema>;

export const userPermissionsSchema = z.object({
  userId: idSchema,
  role: roleProfileSchema,
  isAdmin: z.boolean(),
  effective: z.array(z.string()),
  roleDefaults: z.array(z.string()),
  userGrants: z.array(userGrantSchema),
});
export type UserPermissions = z.infer<typeof userPermissionsSchema>;

export const roleDefaultsSchema = z.object({
  role: roleProfileSchema,
  permissions: z.array(z.string()),
});
export type RoleDefaults = z.infer<typeof roleDefaultsSchema>;

export const permissionAuditEntrySchema = z.object({
  id: idSchema,
  userId: idSchema.nullable(),
  userName: z.string().nullable(),
  role: z.string().nullable(),
  permission: z.string(),
  displayName: z.string(),
  action: z.enum(["granted", "revoked"]),
  actorName: z.string(),
  notes: z.string().nullable(),
  createdAt: z.string(),
});
export type PermissionAuditEntry = z.infer<typeof permissionAuditEntrySchema>;

export interface PermissionAuditFilter {
  userId?: number;
  permission?: string;
  dateFrom?: string;
  dateTo?: string;
}

export const grantPermissionSchema = z.object({
  userId: idSchema,
  permissionName: z.string().min(1, "Choose a permission"),
  notes: z.string().trim().max(500).optional(),
});
export type GrantPermissionInput = z.infer<typeof grantPermissionSchema>;

export const okSchema = z.null().transform((): void => undefined);
