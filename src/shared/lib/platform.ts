import { isTauri } from "./tauri";

/**
 * True inside the Tauri Android shell (phones and Chromebooks running the APK).
 * Android is always a LAN client of the desktop server: no local database, no
 * embedded server, so every call goes over HTTP to the configured server URL.
 */
export function isAndroidApp(): boolean {
  return isTauri() && typeof navigator !== "undefined" && /Android/i.test(navigator.userAgent);
}

/** The phone shell needs a server address before anything else can work. */
export function requiresServerUrl(): boolean {
  return isAndroidApp();
}
