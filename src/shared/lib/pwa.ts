import { isTauri } from "./tauri";

/** Chromium's deferred install prompt is not in the standard DOM typings. */
export interface BeforeInstallPromptEvent extends Event {
  prompt(): Promise<void>;
  userChoice: Promise<{ outcome: "accepted" | "dismissed"; platform: string }>;
}

/**
 * Register the app-shell service worker only for real browser clients in a
 * production build. Tauri's webview uses local files/IPC and must not cache
 * API-shaped responses, and Vite dev has its own asset pipeline.
 */
export function registerServiceWorker(): void {
  if (typeof window === "undefined" || isTauri() || !import.meta.env.PROD) return;
  if (!("serviceWorker" in navigator)) return;

  window.addEventListener(
    "load",
    () => {
      void navigator.serviceWorker.register("/sw.js", { scope: "/" }).catch((error: unknown) => {
        console.warn("Service worker registration failed", error);
      });
    },
    { once: true },
  );
}
