import { Outlet } from "react-router-dom";

import { DesktopHost } from "@/features/desktop/components/DesktopHost";
import { OfflineBanner } from "@/features/connect/components/OfflineBanner";

/**
 * Pathless root route: chrome that every screen shares, login and connect
 * included. Lives inside the router so the strip's "Change server" link works.
 * The offline flag itself comes from the global query/mutation caches in
 * `shared/lib/queryClient.ts` (provided by `app/providers.tsx`).
 */
export function RootLayout() {
  return (
    <>
      <OfflineBanner />
      <DesktopHost />
      <Outlet />
    </>
  );
}
