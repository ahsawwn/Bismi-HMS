import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";

import { getOpdVitalsRequirement, getVisitVitals, getVitalsThresholds, recordOpdVitals } from "../api/opdVitalsApi";

export const opdVitalsKeys = {
  visit: (visitId: number) => ["opd-vitals", "visit", visitId] as const,
  thresholds: () => ["opd-vitals", "thresholds"] as const,
  requirement: () => ["opd-vitals", "requirement"] as const,
};

/** Polls while the consult is open, so vitals a nurse saves meanwhile appear. */
export function useVisitVitals(visitId: number, enabled = true) {
  return useQuery({
    queryKey: opdVitalsKeys.visit(visitId),
    queryFn: () => getVisitVitals(visitId),
    enabled,
    refetchInterval: 30_000,
  });
}

/** Rarely changes; kept for the session instead of refetched per card. */
export function useVitalsThresholds() {
  return useQuery({
    queryKey: opdVitalsKeys.thresholds(),
    queryFn: getVitalsThresholds,
    staleTime: Infinity,
  });
}

/** Whether an OPD/walk-in-lab consult needs vitals before it can complete. */
export function useOpdVitalsRequirement() {
  return useQuery({
    queryKey: opdVitalsKeys.requirement(),
    queryFn: getOpdVitalsRequirement,
    staleTime: Infinity,
  });
}

/** The doctor recording vitals directly, same endpoint a nurse uses. */
export function useRecordOpdVitals(visitId: number) {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (vitals: Record<string, unknown>) => recordOpdVitals(visitId, vitals),
    onSuccess: () => {
      void queryClient.invalidateQueries({ queryKey: opdVitalsKeys.visit(visitId) });
    },
  });
}
