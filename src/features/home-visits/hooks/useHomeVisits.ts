import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";

import { patientKeys } from "@/features/patients/hooks/usePatients";
import { invalidateFinancialViews } from "@/shared/lib/query-invalidation";
import { getHomeVisit, getHomeVisitDefaults, scheduleHomeVisit } from "../api/homeVisitApi";

export function useScheduleHomeVisit() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: scheduleHomeVisit,
    onSuccess: () =>
      Promise.all([
        invalidateFinancialViews(queryClient),
        queryClient.invalidateQueries({ queryKey: patientKeys.all }),
      ]),
  });
}

export function useHomeVisit(visitId: number | null) {
  return useQuery({
    queryKey: ["home-visit", visitId],
    queryFn: () => getHomeVisit(visitId as number),
    enabled: visitId !== null,
  });
}

/** Charge/duration defaults for a fresh Schedule Home Visit form. */
export function useHomeVisitDefaults() {
  return useQuery({
    queryKey: ["home-visit-defaults"],
    queryFn: getHomeVisitDefaults,
    staleTime: 5 * 60 * 1000,
  });
}
