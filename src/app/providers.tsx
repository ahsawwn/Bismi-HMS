import type { ReactNode } from "react";
import { QueryClientProvider } from "@tanstack/react-query";
import { ThemeProvider } from "next-themes";

import { AuthProvider } from "@/features/auth/providers/AuthProvider";
import { ServerGate } from "@/features/connect/components/ServerGate";
import { Toaster } from "@/shared/components/ui/sonner";
// queryClient carries the global onError/onSuccess that drive the offline
// strip (rendered by app/RootLayout.tsx inside the router).
import { queryClient } from "@/shared/lib/queryClient";
import { NotificationStream } from "./NotificationStream";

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
