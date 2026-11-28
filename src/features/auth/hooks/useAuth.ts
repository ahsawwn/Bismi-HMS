import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";

import { changePassword, getAuthStatus, login, logout, setupAdmin } from "../api/authApi";
import { readCachedAuthStatus } from "../lib/cachedSession";

export const authKeys = {
  all: ["auth"] as const,
  status: () => [...authKeys.all, "status"] as const,
};

export function useAuthStatus() {
  return useQuery({
    queryKey: authKeys.status(),
    queryFn: getAuthStatus,
    placeholderData: readCachedAuthStatus,
    retry: false,
    refetchOnWindowFocus: false,
  });
}

function useInvalidateAuth() {
  const queryClient = useQueryClient();
  return () => queryClient.invalidateQueries({ queryKey: authKeys.all });
}

export function useSetupAdmin() {
  const invalidate = useInvalidateAuth();
  return useMutation({ mutationFn: setupAdmin, onSuccess: invalidate });
}

export function useLogin() {
  const invalidate = useInvalidateAuth();
  return useMutation({ mutationFn: login, onSuccess: invalidate });
}

export function useLogout() {
  const invalidate = useInvalidateAuth();
  return useMutation({ mutationFn: logout, onSuccess: invalidate });
}

export function useChangePassword() {
  const invalidate = useInvalidateAuth();
  return useMutation({ mutationFn: changePassword, onSuccess: invalidate });
}
