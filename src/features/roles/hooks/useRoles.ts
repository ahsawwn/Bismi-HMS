import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";

import { authKeys } from "@/features/auth/hooks/useAuth";
import { userKeys } from "@/features/users/hooks/useUsers";
import {
  createRole,
  listRoleCapabilityChanges,
  listRoleProfiles,
  listRoles,
  undoRoleCapabilityChange,
  updateRole,
} from "../api/roleApi";

export const roleKeys = {
  all: ["roles"] as const,
  list: () => [...roleKeys.all, "list"] as const,
  profiles: () => [...roleKeys.all, "profiles"] as const,
  changes: () => [...roleKeys.all, "changes"] as const,
};

export function useRoles() {
  return useQuery({ queryKey: roleKeys.list(), queryFn: listRoles, staleTime: 60_000 });
}

export function useRoleProfiles() {
  return useQuery({
    queryKey: roleKeys.profiles(),
    queryFn: listRoleProfiles,
    staleTime: 5 * 60_000,
  });
}

function useInvalidateRoles() {
  const queryClient = useQueryClient();
  return () => {
    void queryClient.invalidateQueries({ queryKey: roleKeys.all });
    void queryClient.invalidateQueries({ queryKey: authKeys.all });
    void queryClient.invalidateQueries({ queryKey: userKeys.all });
  };
}

export function useCreateRole() {
  const invalidate = useInvalidateRoles();
  return useMutation({ mutationFn: createRole, onSuccess: invalidate });
}

export function useUpdateRole() {
  const invalidate = useInvalidateRoles();
  return useMutation({
    mutationFn: ({ code, input }: { code: string; input: Parameters<typeof updateRole>[1] }) =>
      updateRole(code, input),
    onSuccess: invalidate,
  });
}

export function useRoleCapabilityChanges() {
  return useQuery({
    queryKey: roleKeys.changes(),
    queryFn: listRoleCapabilityChanges,
    staleTime: 15_000,
  });
}

export function useUndoRoleCapabilityChange() {
  const invalidate = useInvalidateRoles();
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: undoRoleCapabilityChange,
    onSuccess: () => {
      invalidate();
      void queryClient.invalidateQueries({ queryKey: roleKeys.changes() });
    },
  });
}
