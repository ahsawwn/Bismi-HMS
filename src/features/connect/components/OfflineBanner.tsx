import { useEffect } from "react";
import { useIsFetching, useQueryClient } from "@tanstack/react-query";
import { RefreshCw, WifiOff } from "lucide-react";

import { Button } from "@/shared/components/ui/button";
import { useIsOffline } from "@/shared/lib/connectivity";
import { ChangeServerLink } from "./ChangeServerLink";

/**
 * Top strip shown while the last API call failed with NETWORK_ERROR (set by
 * the global query/mutation caches in `queryClient.ts`). It clears itself on
 * the next successful call. While offline it refetches what is on screen
 * every 10s, so "reconnecting…" is true; Retry does it now.
 */
const RECONNECT_MS = 10_000;

export function OfflineBanner() {
  const offline = useIsOffline();
  const queryClient = useQueryClient();
  const fetching = useIsFetching() > 0;

  useEffect(() => {
    if (!offline) return;
    const id = window.setInterval(() => {
      void queryClient.refetchQueries({ type: "active" });
    }, RECONNECT_MS);
    return () => window.clearInterval(id);
  }, [offline, queryClient]);

  if (!offline) return null;

  return (
    <div
      role="status"
      aria-live="polite"
      className="fixed inset-x-0 top-0 z-50 flex items-center justify-center gap-2 border-b bg-foreground px-3 pb-1.5 pt-[calc(0.375rem+env(safe-area-inset-top))] text-sm text-background shadow-sm"
    >
      <WifiOff className="size-4 shrink-0 text-destructive" aria-hidden="true" />
      <span className="truncate">Offline — reconnecting…</span>
      <Button
        size="sm"
        variant="secondary"
        className="h-11 shrink-0 sm:h-8"
        loading={fetching}
        onClick={() => void queryClient.refetchQueries({ type: "active" })}
      >
        <RefreshCw aria-hidden="true" /> Retry
      </Button>
      <ChangeServerLink
        compact
        className="h-11 min-w-11 shrink-0 sm:h-8 text-background hover:bg-background/15 hover:text-background"
      />
    </div>
  );
}
