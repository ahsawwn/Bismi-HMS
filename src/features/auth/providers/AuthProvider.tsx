import { createContext, useContext, useEffect, useMemo, type ReactNode } from "react";
import { useQueryClient } from "@tanstack/react-query";
import { toast } from "sonner";

import { SESSION_EXPIRED_EVENT } from "@/shared/lib/api";
import { authKeys, resetSessionQueries, useAuthStatus } from "../hooks/useAuth";
import type { AuthStatus, SessionUser } from "../schemas/authSchema";

interface AuthContextValue {
  status: AuthStatus | undefined;
  user: SessionUser | null;
  hasUsers: boolean;
  mustChangePassword: boolean;
  isPending: boolean;
  isError: boolean;
  error: Error | null;
  refetch: () => void;
}

const AuthContext = createContext<AuthContextValue | null>(null);

export function AuthProvider({ children }: { children: ReactNode }) {
  const statusQuery = useAuthStatus();
  const queryClient = useQueryClient();

  useEffect(() => {
    const onExpired = () => {
      // A wrong password also returns UNAUTHORIZED; only a live session expires.
      if (queryClient.getQueryData<AuthStatus>(authKeys.status())?.currentUser) {
        toast.error("Session expired — please log in again.", { id: "session-expired" });
      }
      queryClient.setQueryData<AuthStatus>(authKeys.status(), (current) =>
        current ? { ...current, currentUser: null, mustChangePassword: false } : current,
      );
      // After the shell has unmounted, so nothing refetches without a token.
      window.setTimeout(() => resetSessionQueries(queryClient), 0);
    };
    window.addEventListener(SESSION_EXPIRED_EVENT, onExpired);
    return () => window.removeEventListener(SESSION_EXPIRED_EVENT, onExpired);
  }, [queryClient]);

  const value = useMemo<AuthContextValue>(
    () => ({
      status: statusQuery.data,
      user: statusQuery.data?.currentUser ?? null,
      hasUsers: statusQuery.data?.hasUsers ?? false,
      mustChangePassword: statusQuery.data?.mustChangePassword ?? false,
      isPending: statusQuery.isPending,
      isError: statusQuery.isError,
      error: statusQuery.error,
      refetch: () => void statusQuery.refetch(),
    }),
    [statusQuery],
  );

  return <AuthContext.Provider value={value}>{children}</AuthContext.Provider>;
}

export function useAuth(): AuthContextValue {
  const value = useContext(AuthContext);
  if (!value) throw new Error("useAuth must be used inside AuthProvider");
  return value;
}
