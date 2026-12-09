import { useMutation, useQuery, useQueryClient, type QueryClient } from "@tanstack/react-query";

import { changePasswordAndSignIn, getAuthStatus, login, logout, setupAdmin } from "../api/authApi";
import type { ChangePasswordInput } from "../schemas/authSchema";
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

/**
 * Every cached query belongs to the signed-in user (their shift, their queue,
 * their money views). Drop all of it when the user changes, so the next login
 * never renders the previous session's answers — e.g. a cached "no shift"
 * showing "Open a shift" to someone the server says already has one.
 */
export function resetSessionQueries(queryClient: QueryClient) {
  queryClient.removeQueries({ predicate: (query) => query.queryKey[0] !== authKeys.all[0] });
}

function useInvalidateAuth() {
  const queryClient = useQueryClient();
  return () => queryClient.invalidateQueries({ queryKey: authKeys.all });
}

/** Login: the signed-in shell is not mounted yet, so clear first. */
function useStartSession() {
  const queryClient = useQueryClient();
  return () => {
    resetSessionQueries(queryClient);
    return queryClient.invalidateQueries({ queryKey: authKeys.all });
  };
}

/**
 * Logout: wait until auth says signed out (the shell unmounts), then clear.
 * Clearing first would make the still-mounted shell refetch without a token.
 */
function useEndSession() {
  const queryClient = useQueryClient();
  return async () => {
    await queryClient.invalidateQueries({ queryKey: authKeys.all });
    resetSessionQueries(queryClient);
  };
}

export function useSetupAdmin() {
  const invalidate = useInvalidateAuth();
  return useMutation({ mutationFn: setupAdmin, onSuccess: invalidate });
}

export function useLogin() {
  const invalidate = useStartSession();
  return useMutation({ mutationFn: login, onSuccess: invalidate });
}

export function useLogout() {
  const invalidate = useEndSession();
  return useMutation({ mutationFn: logout, onSuccess: invalidate });
}

/** Changes the password, then signs back in with it (the server ends every session). */
export function useChangePassword() {
  const invalidate = useStartSession();
  return useMutation({
    mutationFn: ({ username, ...input }: ChangePasswordInput & { username: string }) =>
      changePasswordAndSignIn(input, username),
    onSuccess: invalidate,
  });
}
