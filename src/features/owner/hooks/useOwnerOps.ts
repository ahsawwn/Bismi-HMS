import { useQuery } from "@tanstack/react-query";

import { getOwnerOps } from "../api/ownerApi";

export const ownerKeys = { ops: ["owner", "ops"] as const };

/** Live board — refreshes every 15 seconds. */
export function useOwnerOps() {
  return useQuery({ queryKey: ownerKeys.ops, queryFn: getOwnerOps, refetchInterval: 15_000 });
}
