import { useQuery } from "@tanstack/react-query";

import { isDesktopShell } from "@/features/desktop/api/desktopApi";
import { checkForUpdate } from "../api/updateApi";

const SIX_HOURS_MS = 6 * 60 * 60 * 1000;

/**
 * Silent on failure: `check_for_update` itself never throws for an offline
 * hospital or an unreachable GitHub — it resolves `available: false`. Desktop
 * only; the web/Android clients have no local updater to check.
 */
export function useUpdateCheck(enabled: boolean) {
  return useQuery({
    queryKey: ["update", "check"],
    queryFn: checkForUpdate,
    enabled: enabled && isDesktopShell(),
    refetchInterval: SIX_HOURS_MS,
    refetchOnWindowFocus: false,
    retry: false,
  });
}
