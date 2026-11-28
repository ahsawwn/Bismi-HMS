import { useMutation, useQueryClient } from "@tanstack/react-query";

import { createReceptionVisit } from "../api/receptionApi";
import { invalidateFinancialViews } from "@/shared/lib/query-invalidation";

export function useCreateReceptionVisit() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: createReceptionVisit,
    onSuccess: () => invalidateFinancialViews(queryClient),
  });
}
