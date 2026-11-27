import { isTauri } from "./tauri";

const STORE_FILE = "client.json";
const SERVER_URL_KEY = "server.url";
const WEB_KEY = "bch.server.url";

let cached: Promise<string | null> | null = null;

async function loadServerUrl(): Promise<string | null> {
  let raw: string | null = null;
  if (isTauri()) {
    try {
      const { load } = await import("@tauri-apps/plugin-store");
      const store = await load(STORE_FILE, { autoSave: true });
      raw = (await store.get<string>(SERVER_URL_KEY)) ?? null;
    } catch {
      raw = null;
    }
  } else if (typeof window !== "undefined") {
    raw = window.localStorage.getItem(WEB_KEY);
  }
  return raw ? normalizeServerUrl(raw) : null;
}

/** A configured LAN server turns even the desktop app into an HTTP client. */
export function getServerUrl(): Promise<string | null> {
  cached ??= loadServerUrl();
  return cached;
}

export async function setServerUrl(url: string | null): Promise<void> {
  if (isTauri()) {
    const { load } = await import("@tauri-apps/plugin-store");
    const store = await load(STORE_FILE, { autoSave: true });
    await store.set(SERVER_URL_KEY, url ?? "");
    await store.save();
  } else if (typeof window !== "undefined") {
    if (url) window.localStorage.setItem(WEB_KEY, url);
    else window.localStorage.removeItem(WEB_KEY);
  }
  cached = Promise.resolve(url ? normalizeServerUrl(url) : null);
}

/** Accept only explicit http(s) origins so LAN addresses cannot be injected. */
export function normalizeServerUrl(input: string): string | null {
  const trimmed = input.trim();
  if (!trimmed) return null;
  try {
    const url = new URL(trimmed);
    if (url.protocol !== "http:" && url.protocol !== "https:") return null;
    if (!url.hostname) return null;
    return `${url.protocol}//${url.host}`;
  } catch {
    return null;
  }
}
