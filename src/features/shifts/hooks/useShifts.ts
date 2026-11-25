import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";

import { closeShift, getActiveShift, listShifts, openShift } from "../api/shiftApi";

export const shiftKeys = {
  all: ["shifts"] as const,
  active: () => [...shiftKeys.all, "active"] as const,
  list: () => [...shiftKeys.all, "list"] as const,
};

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
