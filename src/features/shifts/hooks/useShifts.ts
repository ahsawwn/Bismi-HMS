import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";

import {
  closeShift,
  getActiveShift,
  getCurrentShift,
  listShifts,
  openShift,
} from "../api/shiftApi";

export const shiftKeys = {
  all: ["shifts"] as const,
  active: () => [...shiftKeys.all, "active"] as const,
  current: () => [...shiftKeys.all, "current"] as const,
  list: () => [...shiftKeys.all, "list"] as const,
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

function useInvalidateShifts() {
  const queryClient = useQueryClient();
  return () => queryClient.invalidateQueries({ queryKey: shiftKeys.all });
}

export function useOpenShift() {
  const invalidate = useInvalidateShifts();
  return useMutation({ mutationFn: openShift, onSuccess: invalidate });
}

export function useCloseShift() {
  const invalidate = useInvalidateShifts();
  return useMutation({ mutationFn: closeShift, onSuccess: invalidate });
}
