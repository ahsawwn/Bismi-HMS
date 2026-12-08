import { useMutation, useQueryClient } from "@tanstack/react-query";

import { invalidateFinancialViews } from "@/shared/lib/query-invalidation";
import { closeOrphanedShift, resumeOrphanedShift } from "../api/shiftRecoveryApi";

export function useResumeOrphanedShift() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: resumeOrphanedShift,
    onSuccess: () => invalidateFinancialViews(queryClient),
  });
}

export function useCloseOrphanedShift() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: closeOrphanedShift,
    onSuccess: async () => {
      await Promise.all([
        invalidateFinancialViews(queryClient),
        queryClient.invalidateQueries({ queryKey: ["attendance"] }),
      ]);
    },
  });
}
