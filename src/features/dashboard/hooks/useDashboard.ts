import { useQuery } from "@tanstack/react-query";

import { getDashboardSummary } from "../api/dashboardApi";

export const dashboardKeys = {
  all: ["dashboard"] as const,
  summary: () => [...dashboardKeys.all, "summary"] as const,
};

export function useDashboardSummary() {
  return useQuery({
    queryKey: dashboardKeys.summary(),
    queryFn: getDashboardSummary,
    refetchInterval: 30_000,
  });
}
