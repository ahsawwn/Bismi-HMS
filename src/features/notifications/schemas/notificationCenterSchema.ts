import { z } from "zod";

import { idSchema } from "@/shared/schemas/primitives";

/** One row of the per-user notification center (`notification_queue`). */
export const appNotificationSchema = z.object({
  id: idSchema,
  userId: idSchema,
  senderUserId: idSchema.nullable(),
  // Open-ended: roster, staff_call and future kinds share one table.
  kind: z.string(),
  title: z.string(),
  body: z.string(),
  payload: z.unknown(),
  scheduledFor: z.string(),
  readAt: z.string().nullable(),
  createdAt: z.string(),
});

export const callTargetSchema = z.object({
  id: idSchema,
  fullName: z.string(),
  roleLabel: z.string(),
});

export const callStaffSchema = z.object({
  targetUserId: idSchema,
  message: z.string().trim().min(1, "Enter a message").max(200, "Keep it under 200 characters"),
  visitId: idSchema.nullable().optional(),
  urgent: z.boolean(),
});

export type AppNotification = z.infer<typeof appNotificationSchema>;
export type CallTarget = z.infer<typeof callTargetSchema>;
export type CallStaffInput = z.infer<typeof callStaffSchema>;

export const callStaffFormSchema = z.object({
  targetUserId: z.number().int().positive("Choose who to call"),
  message: z.string().trim().min(1, "Pick or type a message").max(200, "Keep it under 200 characters"),
  urgent: z.boolean(),
});

export type CallStaffFormInput = z.infer<typeof callStaffFormSchema>;
