import { z } from "zod";

import { taskPrioritySchema, taskTargetTypeSchema } from "./taskSchema";

/** Create Task dialog. Only the target field matching `targetType` is sent. */
export const createTaskFormSchema = z
  .object({
    title: z.string().trim().min(1, "Title is required").max(120, "At most 120 characters"),
    description: z.string().max(1000, "At most 1000 characters"),
    priority: taskPrioritySchema,
    targetType: taskTargetTypeSchema,
    targetUserId: z.number().int().nullable(),
    targetRole: z.string().nullable(),
    targetGroupId: z.number().int().nullable(),
    targetVisitId: z.number().int().nullable(),
    targetBedId: z.number().int().nullable(),
    /** Minutes; null = never expires. */
    expiresInMinutes: z.number().int().nullable(),
  })
  .refine((v) => v.targetType !== "user" || v.targetUserId !== null, {
    path: ["targetUserId"],
    message: "Pick a person",
  })
  .refine((v) => v.targetType !== "role" || v.targetRole !== null, {
    path: ["targetRole"],
    message: "Pick a role",
  })
  .refine((v) => v.targetType !== "group" || v.targetGroupId !== null, {
    path: ["targetGroupId"],
    message: "Pick a group",
  });
export type CreateTaskForm = z.infer<typeof createTaskFormSchema>;

export const emptyTaskForm: CreateTaskForm = {
  title: "",
  description: "",
  priority: "normal",
  targetType: "role",
  targetUserId: null,
  targetRole: "nurse",
  targetGroupId: null,
  targetVisitId: null,
  targetBedId: null,
  expiresInMinutes: null,
};
