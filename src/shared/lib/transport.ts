import { isAndroidApp } from "./platform";
import type { CommandError } from "./tauri";

/**
 * A LAN server that is off (or a firewall that drops packets) never refuses
 * the connection, so without a deadline a request would hang for minutes and
 * the offline strip would never show.
 */
const DEFAULT_TIMEOUT_MS = 20_000;
/** The connect screen's Test button: staff are waiting on it. */
export const PROBE_TIMEOUT_MS = 6_000;
/** Generated PDFs can take a while to build and send over Wi-Fi. */
export const DOWNLOAD_TIMEOUT_MS = 60_000;

/**
 * The fetch used for every HTTP call. Android's WebView would apply CORS and
 * mixed-content rules to plain-http LAN addresses, so the Android shell sends
 * requests through the native Tauri HTTP plugin instead. Its `fetch` has the
 * standard signature. Browsers and the desktop shell keep `window.fetch`.
 * Every request gets a deadline unless the caller passes its own signal.
 */
export async function transportFetch(
  input: string,
  init: RequestInit = {},
  timeoutMs = DEFAULT_TIMEOUT_MS,
): Promise<Response> {
  const withDeadline: RequestInit = { ...init, signal: init.signal ?? AbortSignal.timeout(timeoutMs) };
  if (isAndroidApp()) {
    const { fetch: tauriFetch } = await import("@tauri-apps/plugin-http");
    return tauriFetch(input, withDeadline);
  }
  return window.fetch(input, withDeadline);
}

/** A request that never reached the server (refused, dropped or timed out). */
export function networkError(error: unknown): CommandError {
  const timedOut = error instanceof Error && (error.name === "TimeoutError" || error.name === "AbortError");
  return {
    code: "NETWORK_ERROR",
    message: timedOut
      ? "The server did not answer in time"
      : error instanceof Error
        ? error.message
        : "Network request failed",
  };
}
