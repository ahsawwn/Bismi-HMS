import { z } from "zod";

import { idSchema } from "@/shared/schemas/primitives";
import {
  capabilitySchema,
  roleCodeSchema,
  roleProfileSchema,
  roleSchema,
} from "@/features/auth/schemas/authSchema";

export const userSchema = z.object({
  id: idSchema,
  username: z.string().min(1),
  fullName: z.string().min(1),
  role: roleSchema,
  roleCode: roleCodeSchema,
  roleLabel: z.string().min(1),
  permissions: z.array(capabilitySchema),
  active: z.boolean(),
  mustChangePassword: z.boolean(),
  createdAt: z.string(),
  lastLoginAt: z.string().nullable(),
  staffId: idSchema.nullable().optional(),
  doctorId: idSchema.nullable().optional(),
});

export type User = z.infer<typeof userSchema>;

export const createUserSchema = z.object({
  username: z.string().min(3).max(30),
  fullName: z.string().min(2).max(100),
  password: z
    .string()
    .min(8)
    .max(128)
    .regex(/[A-Za-z]/, "Password must contain a letter")
    .regex(/[0-9]/, "Password must contain a digit"),
  roleCode: roleCodeSchema,
  staffId: idSchema.nullable().optional(),
  doctorId: idSchema.nullable().optional(),
});

export type CreateUserInput = z.infer<typeof createUserSchema>;

export const createUserFormSchema = createUserSchema
  .extend({
    confirmPassword: z.string().min(8),
    roleProfile: roleProfileSchema,
  })
  .refine((values) => values.password === values.confirmPassword, {
    message: "Passwords do not match",
    path: ["confirmPassword"],
  })
  .refine((values) => values.roleProfile !== "doctor" || (values.doctorId ?? 0) > 0, {
    message: "Pick the doctor this account belongs to",
    path: ["doctorId"],
  })
  .refine((values) => values.roleProfile !== "nurse" || (values.staffId ?? 0) > 0, {
    message: "Link the nurse's staff record (it carries the ward)",
    path: ["staffId"],
  });

export type CreateUserFormValues = z.infer<typeof createUserFormSchema>;

export const updateUserSchema = z
  .object({
    fullName: z.string().min(2).max(100),
    roleCode: roleCodeSchema,
    roleProfile: roleProfileSchema.optional(),
    active: z.boolean(),
    staffId: idSchema.nullable().optional(),
    doctorId: idSchema.nullable().optional(),
  })
  .refine((values) => values.roleProfile !== "doctor" || (values.doctorId ?? 0) > 0, {
    message: "Pick the doctor this account belongs to",
    path: ["doctorId"],
  })
  .refine((values) => values.roleProfile !== "nurse" || (values.staffId ?? 0) > 0, {
    message: "Link the nurse's staff record (it carries the ward)",
    path: ["staffId"],
  });

export type UpdateUserInput = z.infer<typeof updateUserSchema>;

export const resetUserPasswordSchema = z.object({
  password: z
    .string()
    .min(8)
    .max(128)
    .regex(/[A-Za-z]/, "Password must contain a letter")
    .regex(/[0-9]/, "Password must contain a digit"),
});

export type ResetUserPasswordInput = z.infer<typeof resetUserPasswordSchema>;

export const resetUserPasswordFormSchema = resetUserPasswordSchema.extend({
  confirmPassword: z.string().min(8),
}).refine((values) => values.password === values.confirmPassword, {
  message: "Passwords do not match",
  path: ["confirmPassword"],
});

export type ResetUserPasswordFormValues = z.infer<typeof resetUserPasswordFormSchema>;
