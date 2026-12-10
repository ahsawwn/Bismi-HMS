import { isTauri } from "./tauri";

/**
 * Opens an http(s) link outside the app: the system browser (or the app that
 * claims it, e.g. WhatsApp for wa.me) on desktop, a new tab on the LAN web app.
 */
export async function openExternal(url: string): Promise<void> {
  if (!/^https?:\/\//.test(url)) throw new Error("Only web links can be opened");
  if (isTauri()) {
    const { openUrl } = await import("@tauri-apps/plugin-opener");
    await openUrl(url);
    return;
  }
  window.open(url, "_blank", "noopener,noreferrer");
}
