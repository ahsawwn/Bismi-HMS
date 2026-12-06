import { hasCapability } from "@/features/auth/lib/permissions";
import { useAuth } from "@/features/auth/providers/AuthProvider";

/** UI gating only; the server re-checks every command. */
export function useBloodAccess() {
  const { user } = useAuth();
  return {
    /** Receive, cross-match, verify, issue, discard, return. */
    canLab: hasCapability(user, "lab"),
    /** Raise a cross-match request: a doctor or the desk. */
    canRequest: hasCapability(user, "prescriber") || hasCapability(user, "desk"),
    canCancel: hasCapability(user, "prescriber") || hasCapability(user, "desk") || hasCapability(user, "lab"),
    canView: hasCapability(user, "lab") || hasCapability(user, "desk"),
    isAdmin: user?.role === "admin",
    userId: user?.id ?? null,
  };
}
