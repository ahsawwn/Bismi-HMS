import { z } from "zod";

import { idSchema } from "@/shared/schemas/primitives";

export const roleSchema = z.enum(["admin", "manager", "cashier"]);
export type Role = z.infer<typeof roleSchema>;

export const sessionUserSchema = z.object({
  id: idSchema,
  username: z.string().min(1),
  fullName: z.string().min(1),
  role: roleSchema,
});

export type SessionUser = z.infer<typeof sessionUserSchema>;

export const authStatusSchema = z.object({
  hasUsers: z.boolean(),
  currentUser: sessionUserSchema.nullable(),
  mustChangePassword: z.boolean(),
});

export type AuthStatus = z.infer<typeof authStatusSchema>;

export const setupAdminSchema = z.object({
  username: z.string().min(3).max(30),
  fullName: z.string().min(2).max(100),
  password: z.string().min(8).max(128),
});

export type SetupAdminInput = z.infer<typeof setupAdminSchema>;

export const setupAdminFormSchema = setupAdminSchema.extend({
  confirmPassword: z.string().min(8),
}).refine((values) => values.password === values.confirmPassword, {
  message: "Passwords do not match",
  path: ["confirmPassword"],
});

export type SetupAdminFormValues = z.infer<typeof setupAdminFormSchema>;

export const loginSchema = z.object({
  username: z.string().min(1, "Username is required"),
  password: z.string().min(1, "Password is required"),
});

export type LoginInput = z.infer<typeof loginSchema>;

export const changePasswordSchema = z.object({
  currentPassword: z.string().min(1),
  newPassword: z.string().min(8).max(128),
});

export type ChangePasswordInput = z.infer<typeof changePasswordSchema>;

export const changePasswordFormSchema = changePasswordSchema.extend({
  confirmPassword: z.string().min(8),
}).refine((values) => values.newPassword === values.confirmPassword, {
  message: "Passwords do not match",
  path: ["confirmPassword"],
});

export type ChangePasswordFormValues = z.infer<typeof changePasswordFormSchema>;
