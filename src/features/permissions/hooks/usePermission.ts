import { useAuth } from "@/features/auth/providers/AuthProvider";
import { useUserPermissions } from "./usePermissionAdmin";

/**
 * UI hint only — the server checks role AND permission on every wired command.
 * Admins hold every permission implicitly.
 */
export function usePermission(permission: string): { allowed: boolean; loading: boolean } {
  const { user } = useAuth();
  const isAdmin = user?.role === "admin";
  const mine = useUserPermissions(isAdmin ? null : user?.id);
  if (!user) return { allowed: false, loading: false };
  if (isAdmin) return { allowed: true, loading: false };
  return { allowed: mine.data?.effective.includes(permission) ?? false, loading: mine.isPending };
}
