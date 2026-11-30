import { MutationCache, QueryCache, QueryClient } from "@tanstack/react-query";

import { isNetworkError, setOffline } from "./connectivity";

// Every query and mutation reports reachability: a network failure shows the
// offline strip, and the next success hides it.
const onError = (error: unknown) => {
  if (isNetworkError(error)) setOffline(true);
};
const onSuccess = () => setOffline(false);

export const queryClient = new QueryClient({
  queryCache: new QueryCache({ onError, onSuccess }),
  mutationCache: new MutationCache({ onError, onSuccess }),
  defaultOptions: {
    // "always": the default ("online") pauses requests while the device reports
    // no network, so nothing fails, onError never runs and the offline strip
    // never shows. The server is on the LAN (or in-process), so just try it.
    mutations: { networkMode: "always" },
    queries: {
      networkMode: "always",
      staleTime: 15_000,
      // LAN clients must pick up changes made on other machines.
      refetchOnWindowFocus: true,
      refetchOnReconnect: true,
      retry: 1,
    },
  },
});
