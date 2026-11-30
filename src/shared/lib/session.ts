import { setNotificationListener } from "./nativeNotification";
import { isAndroidApp } from "./platform";
import { getServerUrl } from "./serverConfig";
import { invokeCommand, isTauri } from "./tauri";

const TOKEN_KEY = "bch.session.token";
let restoreAttempted = false;

async function tauriStore() {
  const { load } = await import("@tauri-apps/plugin-store");
  return load("session.json", { autoSave: true });
}

export async function readToken(): Promise<string | null> {
  if (!isTauri()) {
    return window.localStorage.getItem(TOKEN_KEY);
  }
  const store = await tauriStore();
  const token = await store.get<string>(TOKEN_KEY);
  return token && token.length > 0 ? token : null;
}

export async function writeToken(token: string | null): Promise<void> {
  if (!isTauri()) {
    if (token) window.localStorage.setItem(TOKEN_KEY, token);
    else window.localStorage.removeItem(TOKEN_KEY);
    return;
  }
  const store = await tauriStore();
  await store.set(TOKEN_KEY, token ?? "");
  await store.save();
  // Signing out must succeed even if the listener cannot be stopped: its own
  // next connect finds the session gone.
  if (!token) await setNotificationListener(false).catch(console.error);
}

/**
 * Tauri keeps the token in tauri-plugin-store; restore it into Rust-managed
 * session state once on launch. Web clients send the token as a bearer header
 * on every request, so no restore step is needed there.
 */
export async function restorePersistedSession(): Promise<void> {
  if (restoreAttempted || !isTauri() || isAndroidApp() || (await getServerUrl()) !== null) return;
  restoreAttempted = true;
  const token = await readToken();
  if (!token) return;
  const result = await invokeCommand<unknown>("restore_session", { token });
  if (!result.ok || result.data === null || result.data === undefined) {
    await writeToken(null);
  }
}
