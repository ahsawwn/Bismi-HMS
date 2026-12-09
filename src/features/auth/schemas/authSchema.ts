import { z } from "zod";

import { idSchema } from "@/shared/schemas/primitives";

/** Editable role code; `role` on a user stays the fixed safety profile. */
export const roleCodeSchema = z
  .string()
  .regex(/^[a-z][a-z0-9_-]{0,39}$/, "Use 1-40 lowercase letters, digits, '_' or '-'");

export const roleProfileSchema = z.enum([
  "admin",
  "reception",
  "doctor",
  "lab",
  "pharmacy",
  "accountant",
  "nurse",
  "cleaner",
]);

export const capabilitySchema = z.enum([
  "authenticated",
  "admin",
  "desk",
  "finance",
  "clinical_read",
  "prescriber",
  "lab",
  "lab_read",
  "pharmacy",
  "queue",
  "consult",
  "duty",
  "doctor_read",
  "print_request",
  "nursing",
]);

export const roleSchema = roleProfileSchema;
export type Role = z.infer<typeof roleSchema>;
export type RoleProfile = Role;
export type Capability = z.infer<typeof capabilitySchema>;

export const sessionUserSchema = z.object({
  id: idSchema,
  username: z.string().min(1),
  fullName: z.string().min(1),
  role: roleSchema,
  roleCode: roleCodeSchema,
  roleLabel: z.string().min(1),
  permissions: z.array(capabilitySchema),
  staffId: idSchema.nullable(),
  doctorId: idSchema.nullable(),
});

export type SessionUser = z.infer<typeof sessionUserSchema>;

export const loginResponseSchema = z.object({
  user: sessionUserSchema,
  token: z.string().min(1),
});

export type LoginResponse = z.infer<typeof loginResponseSchema>;

export const authStatusSchema = z.object({
  hasUsers: z.boolean(),
  currentUser: sessionUserSchema.nullable(),
  mustChangePassword: z.boolean(),
});

export type AuthStatus = z.infer<typeof authStatusSchema>;

export const setupAdminSchema = z.object({
  username: z.string().min(3).max(30),
  fullName: z.string().min(2).max(100),
  password: z
    .string()
    .min(8)
    .max(128)
    .regex(/[A-Za-z]/, "Password must contain a letter")
    .regex(/[0-9]/, "Password must contain a digit"),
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
  newPassword: z
    .string()
    .min(8)
    .max(128)
    .regex(/[A-Za-z]/, "Password must contain a letter")
    .regex(/[0-9]/, "Password must contain a digit")
    .regex(/^\S+$/, "Password must not contain spaces"),
});

export type ChangePasswordInput = z.infer<typeof changePasswordSchema>;

export const changePasswordFormSchema = changePasswordSchema.extend({
  confirmPassword: z.string().min(8),
}).refine((values) => values.newPassword === values.confirmPassword, {
  message: "Passwords do not match",
  path: ["confirmPassword"],
});

export type ChangePasswordFormValues = z.infer<typeof changePasswordFormSchema>;
