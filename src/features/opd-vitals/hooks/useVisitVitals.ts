import { useQuery } from "@tanstack/react-query";

import { getVisitVitals } from "../api/opdVitalsApi";

export const opdVitalsKeys = {
  visit: (visitId: number) => ["opd-vitals", "visit", visitId] as const,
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
