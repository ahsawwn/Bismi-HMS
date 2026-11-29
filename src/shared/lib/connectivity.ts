import { useSyncExternalStore } from "react";

/**
 * "Did the last API call fail because the server could not be reached?"
 * Set by the global query/mutation caches in `queryClient.ts`; read by the
 * offline strip. Any successful call clears it.
 */
let offline = false;
const listeners = new Set<() => void>();

export function setOffline(next: boolean): void {
  if (offline === next) return;
  offline = next;
  listeners.forEach((listener) => listener());
}

function subscribe(listener: () => void): () => void {
  listeners.add(listener);
  return () => listeners.delete(listener);
}

export function useIsOffline(): boolean {
  return useSyncExternalStore(subscribe, () => offline, () => false);
}

export function isNetworkError(error: unknown): boolean {
  return (
    typeof error === "object" &&
    error !== null &&
    "code" in error &&
    (error as { code: unknown }).code === "NETWORK_ERROR"
  );
}
