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

export const updateRoleSchema = roleDefinitionSchema.pick({
  label: true,
  active: true,
  permissions: true,
  sortOrder: true,
});
export type UpdateRoleInput = z.infer<typeof updateRoleSchema>;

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
