import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { toast } from "sonner";

import {
  changeRoleDefault,
  getUserPermissions,
  grantPermission,
  listPermissionAudit,
  listPermissions,
  listRoleDefaultPermissions,
  revokeUserGrant,
} from "../api/permissionApi";
import type { PermissionAuditFilter } from "../schemas/permissionSchema";

export const permissionKeys = {
  all: ["permissions"] as const,
  catalogue: () => [...permissionKeys.all, "catalogue"] as const,
  user: (userId: number) => [...permissionKeys.all, "user", userId] as const,
  roles: () => [...permissionKeys.all, "roles"] as const,
  audit: (filter: PermissionAuditFilter) => [...permissionKeys.all, "audit", filter] as const,
};

export function usePermissionCatalogue() {
  return useQuery({ queryKey: permissionKeys.catalogue(), queryFn: listPermissions, staleTime: 5 * 60_000 });
}

export function useUserPermissions(userId: number | null | undefined) {
  return useQuery({
    queryKey: permissionKeys.user(userId ?? 0),
    queryFn: () => getUserPermissions(userId as number),
    enabled: Boolean(userId),
    staleTime: 30_000,
  });
}

export function useRoleDefaultPermissions() {
  return useQuery({ queryKey: permissionKeys.roles(), queryFn: listRoleDefaultPermissions });
}

export function usePermissionAudit(filter: PermissionAuditFilter) {
  return useQuery({ queryKey: permissionKeys.audit(filter), queryFn: () => listPermissionAudit(filter) });
}

function usePermissionMutation<T>(fn: (input: T) => Promise<void>, success: string) {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: fn,
    onSuccess: () => {
      toast.success(success);
      void queryClient.invalidateQueries({ queryKey: permissionKeys.all });
    },
    onError: (error) => toast.error(error.message),
  });
}

export function useGrantPermission() {
  return usePermissionMutation(grantPermission, "Permission granted");
}

export function useRevokeUserGrant() {
  return usePermissionMutation(revokeUserGrant, "Grant removed");
}

export function useChangeRoleDefault() {
  return usePermissionMutation(changeRoleDefault, "Role default updated");
}
