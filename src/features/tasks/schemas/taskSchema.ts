import { z } from "zod";

export const taskPrioritySchema = z.enum(["low", "normal", "urgent"]);
export const taskStatusSchema = z.enum(["open", "assigned", "in_progress", "completed", "cancelled", "expired"]);
export const taskTargetTypeSchema = z.enum(["user", "role", "group", "broadcast"]);

export const staffTaskSchema = z.object({
  id: z.number().int(),
  title: z.string(),
  description: z.string().nullable(),
  priority: taskPrioritySchema,
  targetType: taskTargetTypeSchema,
  targetUserId: z.number().int().nullable(),
  targetUserName: z.string().nullable(),
  targetRole: z.string().nullable(),
  targetGroupId: z.number().int().nullable(),
  targetGroupName: z.string().nullable(),
  targetVisitId: z.number().int().nullable(),
  patientName: z.string().nullable(),
  targetBedId: z.number().int().nullable(),
  bedNumber: z.string().nullable(),
  wardId: z.number().int().nullable(),
  wardName: z.string().nullable(),
  status: taskStatusSchema,
  assignedToUserId: z.number().int().nullable(),
  assignedToName: z.string().nullable(),
  acceptedAt: z.string().nullable(),
  startedAt: z.string().nullable(),
  completedAt: z.string().nullable(),
  completedNotes: z.string().nullable(),
  createdBy: z.number().int(),
  createdByName: z.string(),
  expiresAt: z.string().nullable(),
  createdAt: z.string(),
});
export type StaffTask = z.infer<typeof staffTaskSchema>;
export type TaskStatus = z.infer<typeof taskStatusSchema>;
export type TaskPriority = z.infer<typeof taskPrioritySchema>;

export const taskEventSchema = z.object({
  id: z.number().int(),
  taskId: z.number().int(),
  eventType: z.string(),
  actorUserId: z.number().int(),
  actorName: z.string(),
  notes: z.string().nullable(),
  createdAt: z.string(),
});
export type TaskEvent = z.infer<typeof taskEventSchema>;

export const taskDetailSchema = z.object({ task: staffTaskSchema, events: z.array(taskEventSchema) });

export const myTasksSchema = z.object({
  open: z.array(staffTaskSchema),
  mine: z.array(staffTaskSchema),
  created: z.array(staffTaskSchema),
});
export type MyTasks = z.infer<typeof myTasksSchema>;

const optionSchema = z.object({ id: z.number().int(), label: z.string() });

export const taskTargetsSchema = z.object({
  users: z.array(z.object({ id: z.number().int(), fullName: z.string(), role: z.string(), roleLabel: z.string() })),
  roles: z.array(z.string()),
  groups: z.array(
    z.object({
      id: z.number().int(),
      name: z.string(),
      groupType: z.string(),
      role: z.string().nullable(),
      memberCount: z.number().int(),
    }),
  ),
  beds: z.array(optionSchema),
  visits: z.array(optionSchema),
});
export type TaskTargets = z.infer<typeof taskTargetsSchema>;
