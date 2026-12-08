import type { ZodType } from "zod";

import { httpCall, httpDownload } from "./http";
import { isAndroidApp } from "./platform";
import { writeToken } from "./session";
import { getServerUrl } from "./serverConfig";
import { invokeCommand, isTauri } from "./tauri";

export type ApiMethod = "GET" | "POST" | "PUT" | "PATCH" | "DELETE";

export const SESSION_EXPIRED_EVENT = "bch:session-expired";

export class ApiError extends Error {
  readonly code: string;
  readonly patientIds?: number[];
  /** Structured detail some errors carry; parse it with a Zod schema before use. */
  readonly data?: Record<string, unknown>;

  constructor(code: string, message: string, patientIds?: number[], data?: Record<string, unknown>) {
    super(message);
    this.name = "ApiError";
    this.code = code;
    this.patientIds = patientIds;
    this.data = data;
  }
}

const AUTH_COMMANDS: Record<string, string> = {
  // `/auth/status` is only the public `{"ok":true}` probe (see httpProbe);
  // the session status lives behind the LAN guard.
  "/auth/session": "get_auth_status",
  "/auth/setup": "setup_admin",
  "/auth/login": "login",
  "/auth/logout": "logout",
  "/auth/change-password": "change_password",
  "/auth/restore": "restore_session",
};

/**
 * The public queue display is the only path whose HTTP route and Tauri
 * command differ. Other paths keep the generic path-to-command mapping.
 */
const PUBLIC_PATH_COMMANDS: Record<string, string> = {
  "/get_queue_display": "get_queue_display",
};
const PUBLIC_HTTP_PATHS: Record<string, string> = {
  "/get_queue_display": "/queue/display",
};

/** One command name for both front doors; HTTP paths stay REST-shaped. */
export function commandForPath(path: string): string {
  const normalized = `/${path.replace(/^\/+/, "")}`;
  if (AUTH_COMMANDS[normalized]) return AUTH_COMMANDS[normalized];
  if (PUBLIC_PATH_COMMANDS[normalized]) return PUBLIC_PATH_COMMANDS[normalized];
  return normalized.replace(/^\/+/, "").replace(/\/+$/, "").replace(/\//g, "_");
}

/**
 * A desktop client configured with a LAN server uses HTTP like a browser so
 * every machine reads and writes the same database. Local desktops keep IPC.
 * Android has no local database, so it always uses HTTP.
 */
export async function usesHttpTransport(): Promise<boolean> {
  return !isTauri() || isAndroidApp() || (await getServerUrl()) !== null;
}

/**
 * Every feature API goes through here. Tauri invokes the identical Rust
 * command; the web build fetches the same command over bearer-authenticated
 * HTTP. Zod validation stays at this API boundary.
 */
export async function apiCall<T>(
  method: ApiMethod,
  path: string,
  body?: Record<string, unknown>,
  schema?: ZodType<T>,
): Promise<T> {
  const normalized = `/${path.replace(/^\/+/, "")}`;
  const result = (await usesHttpTransport())
    ? await httpCall(method, PUBLIC_HTTP_PATHS[normalized] ?? path, body)
    : await invokeCommand<unknown>(commandForPath(path), body);
  if (!result.ok) {
    if (result.error.code === "SESSION_EXPIRED" || result.error.code === "UNAUTHORIZED") {
      await writeToken(null);
      if (typeof window !== "undefined") {
        window.dispatchEvent(new CustomEvent(SESSION_EXPIRED_EVENT));
      }
    }
    throw new ApiError(result.error.code, result.error.message, result.error.patientIds, result.error.data);
  }
  return schema ? schema.parse(result.data) : (result.data as T);
}

/**
 * Commands that describe this device itself (e.g. its LAN address), not
 * hospital data. They always run over local IPC, even on Android where every
 * other call goes to the server; outside the Tauri shell they resolve to null.
 */
export async function deviceCommand<T>(
  command: string,
  schema: ZodType<T>,
  args?: Record<string, unknown>,
): Promise<T | null> {
  if (!isTauri()) return null;
  const result = await invokeCommand<unknown>(command, args);
  if (!result.ok) throw new ApiError(result.error.code, result.error.message);
  return schema.parse(result.data);
}

/**
 * Binary companion to `apiCall`: named web routes that return PDF bytes share
 * the same bearer token and expired-session handling.
 */
export async function apiDownload(path: string): Promise<Blob> {
  const normalized = `/${path.replace(/^\/+/, "")}`;
  const result = await httpDownload(normalized);
  if (!result.ok) {
    if (result.error.code === "SESSION_EXPIRED" || result.error.code === "UNAUTHORIZED") {
      await writeToken(null);
      if (typeof window !== "undefined") {
        window.dispatchEvent(new CustomEvent(SESSION_EXPIRED_EVENT));
      }
    }
    throw new ApiError(result.error.code, result.error.message, result.error.patientIds, result.error.data);
  }
  return result.data;
}
