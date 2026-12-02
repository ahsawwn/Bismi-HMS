import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";

import {
  closeShift,
  createShiftDefinition,
  deleteShift,
  deleteShiftDefinition,
  getActiveShift,
  getCurrentShift,
  listShiftDefinitions,
  listShifts,
  listShiftWork,
  openShift,
  pauseShift,
  resumeShift,
  updateShiftDefinition,
} from "../api/shiftApi";
import type { ShiftWorkQuery } from "../schemas/shiftSchema";
import { invalidateFinancialViews } from "@/shared/lib/query-invalidation";

export const shiftKeys = {
  all: ["shifts"] as const,
  active: () => [...shiftKeys.all, "active"] as const,
  current: () => [...shiftKeys.all, "current"] as const,
  list: () => [...shiftKeys.all, "list"] as const,
  definitions: () => [...shiftKeys.all, "definitions"] as const,
  work: (query: ShiftWorkQuery) => [...shiftKeys.all, "work", query] as const,
};

/** Available to every role and free of billing amounts. */
export function useCurrentShift() {
  return useQuery({
    queryKey: shiftKeys.current(),
    queryFn: getCurrentShift,
    refetchInterval: 30_000,
  });
}

export function useActiveShift() {
  return useQuery({
    queryKey: shiftKeys.active(),
    queryFn: getActiveShift,
    refetchInterval: 30_000,
  });
}

export function useShifts() {
  return useQuery({ queryKey: shiftKeys.list(), queryFn: listShifts });
}

export function useShiftDefinitions() {
  return useQuery({
    queryKey: shiftKeys.definitions(),
    queryFn: listShiftDefinitions,
    staleTime: 60_000,
  });
}

function useInvalidateShifts() {
  const queryClient = useQueryClient();
  return () => invalidateFinancialViews(queryClient);
}

export function useOpenShift() {
  const invalidate = useInvalidateShifts();
  return useMutation({ mutationFn: openShift, onSuccess: invalidate });
}

export function useCloseShift() {
  const invalidate = useInvalidateShifts();
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: closeShift,
    onSuccess: async () => {
      // A non-admin close also checks the closer out with the same code.
      await Promise.all([
        invalidate(),
        queryClient.invalidateQueries({ queryKey: ["attendance"] }),
      ]);
    },
  });
}

export function usePauseShift() {
  const invalidate = useInvalidateShifts();
  return useMutation({ mutationFn: pauseShift, onSuccess: invalidate });
}

export function useResumeShift() {
  const invalidate = useInvalidateShifts();
  return useMutation({ mutationFn: resumeShift, onSuccess: invalidate });
}

export function useShiftWork(query: ShiftWorkQuery, enabled = true) {
  return useQuery({
    queryKey: shiftKeys.work(query),
    queryFn: () => listShiftWork(query),
    enabled: enabled && query.from <= query.to,
    refetchInterval: 60_000,
  });
}

export function useDeleteShift() {
  const invalidate = useInvalidateShifts();
  return useMutation({ mutationFn: deleteShift, onSuccess: invalidate });
}

export function useCreateShiftDefinition() {
  const invalidate = useInvalidateShifts();
  return useMutation({ mutationFn: createShiftDefinition, onSuccess: invalidate });
}

export function useUpdateShiftDefinition() {
  const invalidate = useInvalidateShifts();
  return useMutation({
    mutationFn: ({
      id,
      input,
    }: {
      id: number;
      input: Parameters<typeof updateShiftDefinition>[1];
    }) => updateShiftDefinition(id, input),
    onSuccess: invalidate,
  });
}

export function useDeleteShiftDefinition() {
  const invalidate = useInvalidateShifts();
  return useMutation({ mutationFn: deleteShiftDefinition, onSuccess: invalidate });
}
