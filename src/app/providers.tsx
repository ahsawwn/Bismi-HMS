import type { ReactNode } from "react";
import { QueryClientProvider } from "@tanstack/react-query";
import { ThemeProvider } from "next-themes";

import { AuthProvider, useAuth } from "@/features/auth/providers/AuthProvider";
import { ServerGate } from "@/features/connect/components/ServerGate";
import { Toaster } from "@/shared/components/ui/sonner";
import { useNotificationStream } from "@/shared/hooks/useNotificationStream";
// queryClient carries the global onError/onSuccess that drive the offline
// strip (rendered by app/AppShell.tsx inside the router).
import { queryClient } from "@/shared/lib/queryClient";

/** One SSE connection per signed-in session (see useNotificationStream). */
function NotificationStream() {
  const { user } = useAuth();
  useNotificationStream(user !== null);
  return null;
}

export function Providers({ children }: { children: ReactNode }) {
  return (
    <QueryClientProvider client={queryClient}>
      <ThemeProvider attribute="class" defaultTheme="system" enableSystem disableTransitionOnChange>
        {/* Android: no auth or routes until a server address is saved. */}
        <ServerGate>
          <AuthProvider>
            <NotificationStream />
            {children}
          </AuthProvider>
        </ServerGate>
        <Toaster />
      </ThemeProvider>
    </QueryClientProvider>
  );
}
