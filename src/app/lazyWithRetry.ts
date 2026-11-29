import { lazy, type ComponentType, type LazyExoticComponent } from "react";

type PageComponent = ComponentType<Record<string, unknown>>;

/**
 * A Tauri dev restart briefly invalidates Vite's optimized-dependency URLs, so a
 * lazy route import can fail with "Failed to fetch dynamically imported module".
 * Retry once before letting the route error boundary take over.
 */
export function lazyWithRetry<T extends PageComponent>(
  factory: () => Promise<{ default: T }>,
): LazyExoticComponent<T> {
  return lazy(async () => {
    try {
      return await factory();
    } catch {
      await new Promise((resolve) => window.setTimeout(resolve, 400));
      return factory();
    }
  });
}
