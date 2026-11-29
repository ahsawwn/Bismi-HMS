import { isAndroidApp } from "./platform";

/**
 * The fetch used for every HTTP call. Android's WebView would apply CORS and
 * mixed-content rules to plain-http LAN addresses, so the Android shell sends
 * requests through the native Tauri HTTP plugin instead. Its `fetch` has the
 * standard signature. Browsers and the desktop shell keep `window.fetch`.
 */
export async function transportFetch(input: string, init?: RequestInit): Promise<Response> {
  if (isAndroidApp()) {
    const { fetch: tauriFetch } = await import("@tauri-apps/plugin-http");
    return tauriFetch(input, init);
  }
  return window.fetch(input, init);
}
