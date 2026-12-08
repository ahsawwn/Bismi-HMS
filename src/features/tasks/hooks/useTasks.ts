import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { toast } from "sonner";

import * as api from "../api/taskApi";
import type { CreateTaskForm } from "../schemas/taskForms";

export const taskKeys = {
  all: ["tasks"] as const,
  mine: () => [...taskKeys.all, "mine"] as const,
  every: (status: string, role: string) => [...taskKeys.all, "every", status, role] as const,
  detail: (id: number) => [...taskKeys.all, "detail", id] as const,
  targets: () => [...taskKeys.all, "targets"] as const,
};

/** Phones accept and finish tasks; the desktop refreshes every 15s (and on any SSE notification). */
export function useMyTasks() {
  return useQuery({ queryKey: taskKeys.mine(), queryFn: api.listMyTasks, refetchInterval: 15_000 });
}

export function useAllTasks(status: string, role: string, enabled: boolean) {
  return useQuery({
    queryKey: taskKeys.every(status, role),
    queryFn: () => api.listAllTasks({ status, targetRole: role }),
    refetchInterval: 15_000,
    enabled,
  });
}

export function useTaskDetail(id: number | null) {
  return useQuery({
    queryKey: taskKeys.detail(id ?? 0),
    queryFn: () => api.getTask(id ?? 0),
    enabled: id !== null,
  });
}

export function useTaskTargets(enabled: boolean) {
  return useQuery({ queryKey: taskKeys.targets(), queryFn: api.listTaskTargets, enabled, staleTime: 60_000 });
}

function useTaskMutation<Args>(run: (args: Args) => Promise<unknown>, success: string) {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: run,
    onSuccess: () => {
      void queryClient.invalidateQueries({ queryKey: taskKeys.all });
      toast.success(success);
    },
    onError: (error) => toast.error(error.message),
  });
}

export const useCreateTask = () => useTaskMutation((form: CreateTaskForm) => api.createTask(form), "Task sent");

export const useCancelTask = () =>
  useTaskMutation(({ id, reason }: { id: number; reason: string }) => api.cancelTask(id, reason), "Task cancelled");

export const useReassignTask = () =>
  useTaskMutation(({ id, userId }: { id: number; userId: number }) => api.reassignTask(id, userId), "Task reassigned");
