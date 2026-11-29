import type { ReactNode } from "react";

import { RouteSkeleton } from "@/shared/components/layout/RouteSkeleton";
import { requiresServerUrl } from "@/shared/lib/platform";
import { useServerUrl } from "../hooks/useServerConnection";
import { ConnectToServerScreen } from "./ConnectToServerScreen";

/**
 * Android only: nothing (auth, router, queries) mounts until a server address
 * is saved. Desktop and browsers pass straight through.
 */
export function ServerGate({ children }: { children: ReactNode }) {
  if (!requiresServerUrl()) return <>{children}</>;
  return <AndroidServerGate>{children}</AndroidServerGate>;
}

function AndroidServerGate({ children }: { children: ReactNode }) {
  const serverUrl = useServerUrl();
  if (serverUrl.isPending) return <RouteSkeleton />;
  if (!serverUrl.data) return <ConnectToServerScreen />;
  return <>{children}</>;
}
