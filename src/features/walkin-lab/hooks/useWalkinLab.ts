import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";

import { labKeys } from "@/features/labs/hooks/useLabs";
import { patientKeys } from "@/features/patients/hooks/usePatients";
import { invalidateFinancialViews } from "@/shared/lib/query-invalidation";
import { createWalkinLab, getTurnaroundSettings, saveTurnaroundSettings } from "../api/walkinLabApi";

export function useCreateWalkinLab() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: createWalkinLab,
    onSuccess: () =>
      Promise.all([
        invalidateFinancialViews(queryClient),
        queryClient.invalidateQueries({ queryKey: patientKeys.all }),
        queryClient.invalidateQueries({ queryKey: labKeys.all }),
      ]),
  });
}

const turnaroundKey = ["settings", "lab-turnaround"] as const;

export function useTurnaroundSettings() {
  return useQuery({ queryKey: turnaroundKey, queryFn: getTurnaroundSettings });
}

export function useSaveTurnaroundSettings() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: saveTurnaroundSettings,
    onSuccess: (saved) => queryClient.setQueryData(turnaroundKey, saved),
  });
}
