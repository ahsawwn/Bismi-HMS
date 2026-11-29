import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";

import { writeCachedUser } from "@/features/auth/lib/cachedSession";
import { getLocalIp, getServerUrl, saveServer, testServer } from "../api/connectApi";

export const connectKeys = {
  serverUrl: ["client", "server-url"] as const,
  localIp: ["client", "local-ip"] as const,
};

/** This device's LAN address, so staff can see which subnet to type. */
export function useLocalIp() {
  return useQuery({ queryKey: connectKeys.localIp, queryFn: getLocalIp, staleTime: 60_000, retry: false });
}

/** The saved server address, read from tauri-plugin-store (or localStorage). */
export function useServerUrl() {
  return useQuery({
    queryKey: connectKeys.serverUrl,
    queryFn: getServerUrl,
    staleTime: Infinity,
    retry: false,
    refetchOnWindowFocus: false,
  });
}

export function useTestServer() {
  return useMutation({ mutationFn: testServer });
}

/**
 * Saving a server resets every cached response (refetching the active ones,
 * auth status included), so nothing from another database is ever shown.
 */
export function useSaveServer() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: saveServer,
    onSuccess: async () => {
      writeCachedUser(null);
      await queryClient.resetQueries();
    },
  });
}
