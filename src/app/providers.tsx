import type { ReactNode } from "react";
import { QueryClientProvider } from "@tanstack/react-query";
import { ThemeProvider } from "next-themes";

import { AuthProvider } from "@/features/auth/providers/AuthProvider";
import { ServerGate } from "@/features/connect/components/ServerGate";
import { Toaster } from "@/shared/components/ui/sonner";
import { queryClient } from "@/shared/lib/queryClient";

export function Providers({ children }: { children: ReactNode }) {
  return (
    <QueryClientProvider client={queryClient}>
      <ThemeProvider attribute="class" defaultTheme="system" enableSystem disableTransitionOnChange>
        {/* Android: no auth or routes until a server address is saved. */}
        <ServerGate>
          <AuthProvider>{children}</AuthProvider>
        </ServerGate>
        <Toaster />
      </ThemeProvider>
    </QueryClientProvider>
  );
}
