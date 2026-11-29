import { useIsFetching, useQueryClient } from "@tanstack/react-query";
import { RefreshCw, WifiOff } from "lucide-react";

import { Button } from "@/shared/components/ui/button";
import { useIsOffline } from "@/shared/lib/connectivity";
import { ChangeServerLink } from "./ChangeServerLink";

/**
 * Top strip shown while the hospital server cannot be reached. It clears
 * itself on the next successful call; Retry refetches what is on screen.
 */
export function OfflineBanner() {
  const offline = useIsOffline();
  const queryClient = useQueryClient();
  const fetching = useIsFetching() > 0;
  if (!offline) return null;

  return (
    <div
      role="status"
      aria-live="polite"
      className="fixed inset-x-0 top-0 z-50 flex items-center justify-center gap-2 border-b bg-foreground px-3 pb-1.5 pt-[calc(0.375rem+env(safe-area-inset-top))] text-sm text-background shadow-sm"
    >
      <WifiOff className="size-4 shrink-0 text-destructive" aria-hidden="true" />
      <span className="truncate">Offline — server unreachable, reconnecting…</span>
      <Button
        size="sm"
        variant="secondary"
        className="h-8 shrink-0"
        loading={fetching}
        onClick={() => void queryClient.refetchQueries({ type: "active" })}
      >
        <RefreshCw aria-hidden="true" /> Retry
      </Button>
      <ChangeServerLink className="h-8 shrink-0 text-background hover:bg-background/15 hover:text-background" />
    </div>
  );
}
