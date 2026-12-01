import { useMutation, useQueryClient } from "@tanstack/react-query";

import { patientKeys } from "@/features/patients/hooks/usePatients";
import { invalidateFinancialViews } from "@/shared/lib/query-invalidation";
import { createReceptionVisit } from "../api/receptionApi";

export function useCreateReceptionVisit() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: createReceptionVisit,
    onSuccess: () =>
      Promise.all([
        invalidateFinancialViews(queryClient),
        queryClient.invalidateQueries({ queryKey: patientKeys.all }),
      ]),
  });
}
