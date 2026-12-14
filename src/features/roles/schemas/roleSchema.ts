import { z } from "zod";

import {
  capabilitySchema,
  roleCodeSchema,
  roleProfileSchema,
} from "@/features/auth/schemas/authSchema";

export const roleDefinitionSchema = z.object({
  code: roleCodeSchema,
  label: z.string().min(1).max(50),
  profile: roleProfileSchema,
  active: z.boolean(),
  system: z.boolean(),
  sortOrder: z.number().int().min(0).max(10_000),
  permissions: z.array(capabilitySchema),
});
export type RoleDefinition = z.infer<typeof roleDefinitionSchema>;

export const roleProfileInfoSchema = z.object({
  profile: roleProfileSchema,
  label: z.string().min(1),
  allowedPermissions: z.array(capabilitySchema),
});
export type RoleProfileInfo = z.infer<typeof roleProfileInfoSchema>;

export const createRoleSchema = roleDefinitionSchema.pick({
  code: true,
  label: true,
  profile: true,
  permissions: true,
  sortOrder: true,
});
export type CreateRoleInput = z.infer<typeof createRoleSchema>;

export const updateRoleSchema = roleDefinitionSchema
  .pick({
    label: true,
    active: true,
    permissions: true,
    sortOrder: true,
  })
  .extend({
    /** Admin has typed "REMOVE" in the critical-capability confirmation dialog. */
    confirmed: z.boolean().optional(),
  });
export type UpdateRoleInput = z.infer<typeof updateRoleSchema>;

/** `data` on a 403 CRITICAL_CAPABILITY_REMOVAL_REQUIRES_CONFIRMATION error. */
export const criticalRemovalDetailSchema = z.object({
  roleCode: z.string(),
  roleLabel: z.string(),
  capabilities: z.array(capabilitySchema),
  capabilityLabels: z.array(z.string()),
  affectedUserCount: z.number().int(),
});
export type CriticalRemovalDetail = z.infer<typeof criticalRemovalDetailSchema>;

export const roleCapabilityChangeSchema = z.object({
  id: z.number().int(),
  eventType: z.enum(["role.capability.added", "role.capability.removed"]),
  roleCode: z.string(),
  roleLabel: z.string(),
  capability: capabilitySchema,
  capabilityLabel: z.string(),
  wasCritical: z.boolean(),
  affectedUserCount: z.number().int(),
  actor: z.string().nullable(),
  createdAt: z.string(),
});
export type RoleCapabilityChange = z.infer<typeof roleCapabilityChangeSchema>;

export const roleFormSchema = z
  .object({
    code: roleCodeSchema,
    label: z.string().min(1).max(50),
    profile: roleProfileSchema,
    active: z.boolean(),
    sortOrder: z.number().int().min(0).max(10_000),
    permissions: z.array(capabilitySchema),
  })
  .refine((values) => values.permissions.includes("authenticated"), {
    message: "Every role needs sign-in access",
    path: ["permissions"],
  });
export type RoleFormValues = z.infer<typeof roleFormSchema>;
