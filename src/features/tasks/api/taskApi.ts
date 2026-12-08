import { z } from "zod";

import { apiCall } from "@/shared/lib/api";
import type { CreateTaskForm } from "../schemas/taskForms";
import { myTasksSchema, staffTaskSchema, taskDetailSchema, taskTargetsSchema } from "../schemas/taskSchema";

export const listMyTasks = () => apiCall("GET", "/list_my_tasks", {}, myTasksSchema);

export const listAllTasks = (filter: { status?: string; targetRole?: string }) =>
  apiCall("GET", "/list_all_tasks", { filter }, z.array(staffTaskSchema));

export const getTask = (taskId: number) => apiCall("GET", "/get_task", { taskId }, taskDetailSchema);

export const listTaskTargets = () => apiCall("GET", "/list_task_targets", {}, taskTargetsSchema);

export function createTask(form: CreateTaskForm) {
  const input = {
    title: form.title.trim(),
    description: form.description.trim() || null,
    priority: form.priority,
    targetType: form.targetType,
    targetUserId: form.targetType === "user" ? form.targetUserId : null,
    targetRole: form.targetType === "role" ? form.targetRole : null,
    targetGroupId: form.targetType === "group" ? form.targetGroupId : null,
    targetVisitId: form.targetVisitId,
    targetBedId: form.targetBedId,
    expiresInMinutes: form.expiresInMinutes,
  };
  return apiCall("POST", "/create_task", { input }, staffTaskSchema);
}

export const cancelTask = (taskId: number, reason: string) =>
  apiCall("POST", "/cancel_task", { taskId, reason }, staffTaskSchema);

export const reassignTask = (taskId: number, newUserId: number) =>
  apiCall("POST", "/reassign_task", { taskId, newUserId }, staffTaskSchema);
