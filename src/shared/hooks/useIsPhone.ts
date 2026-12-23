import { useSyncExternalStore } from "react";

const query = window.matchMedia("(width < 48rem)");

function subscribe(onChange: () => void) {
  query.addEventListener("change", onChange);
  return () => query.removeEventListener("change", onChange);
}

/** Below `md:`. Prefer CSS; use this only when the other layout must not mount at all. */
export function useIsPhone(): boolean {
  return useSyncExternalStore(subscribe, () => query.matches);
}
