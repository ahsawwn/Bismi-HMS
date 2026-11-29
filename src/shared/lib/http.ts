import type { CommandError, CommandResult } from "./tauri";
import { requiresServerUrl } from "./platform";
import { readToken } from "./session";
import { getServerUrl } from "./serverConfig";
import { isTauri } from "./tauri";
import { transportFetch } from "./transport";

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null;
}

function errorFrom(payload: unknown, status: number): CommandError {
  if (isRecord(payload)) {
    const code = typeof payload.code === "string" ? payload.code : "HTTP_ERROR";
    const message = typeof payload.message === "string" ? payload.message : `HTTP ${status}`;
    const patientIds = Array.isArray(payload.patientIds)
      ? payload.patientIds.filter((id): id is number => typeof id === "number")
      : undefined;
    return {
      code,
      message,
      ...(patientIds && patientIds.length > 0 ? { patientIds } : {}),
    };
  }
  return { code: "HTTP_ERROR", message: `HTTP ${status}` };
}

function withQuery(path: string, body: unknown): string {
  if (typeof body !== "object" || body === null || Array.isArray(body)) return path;
  const params = new URLSearchParams();
  for (const [key, value] of Object.entries(body)) {
    if (value === undefined || value === null || typeof value === "object") continue;
    params.set(key, String(value));
  }
  const query = params.toString();
  return query ? `${path}?${query}` : path;
}

/** Web transport: fetch with the persisted bearer token. */
async function requestError(response: Response): Promise<CommandError> {
  const text = await response.text();
  let payload: unknown = null;
  if (text) {
    try {
      payload = JSON.parse(text) as unknown;
    } catch {
      // Non-JSON error bodies still produce a useful HTTP error.
    }
  }
  return errorFrom(payload, response.status);
}

const NO_SERVER: CommandError = {
  code: "SERVER_NOT_CONFIGURED",
  message: "No hospital server is set. Enter the server address first.",
};

/** "" means same-origin (browser served by Axum); null means unusable. */
async function resolveOrigin(): Promise<string | null> {
  const url = await getServerUrl();
  if (url) return url;
  return requiresServerUrl() ? null : "";
}

function networkError(error: unknown): CommandError {
  return {
    code: "NETWORK_ERROR",
    message: error instanceof Error ? error.message : "Network request failed",
  };
}

export async function httpCall(
  method: string,
  path: string,
  body?: unknown,
): Promise<CommandResult<unknown>> {
  const token = await readToken();
  const headers: Record<string, string> = {};
  if (token) headers.Authorization = `Bearer ${token}`;
  if (method !== "GET" && body !== undefined) headers["Content-Type"] = "application/json";

  const origin = await resolveOrigin();
  if (origin === null) return { ok: false, error: NO_SERVER };
  const url = method === "GET" ? withQuery(`${origin}/api${path}`, body) : `${origin}/api${path}`;
  try {
    const response = await transportFetch(url, {
      method,
      headers,
      body: method === "GET" || body === undefined ? undefined : JSON.stringify(body),
    });
    const text = await response.text();
    let payload: unknown = null;
    if (text) {
      try {
        payload = JSON.parse(text) as unknown;
      } catch {
        if (response.ok) return { ok: false, error: { code: "INVALID_RESPONSE", message: "Server returned invalid JSON" } };
      }
    }
    if (!response.ok) return { ok: false, error: errorFrom(payload, response.status) };
    return { ok: true, data: payload };
  } catch (error) {
    return { ok: false, error: networkError(error) };
  }
}

/** Web front door for generated PDFs, which cannot be opened from a server path. */
export async function httpDownload(path: string): Promise<CommandResult<Blob>> {
  const token = await readToken();
  const headers: Record<string, string> = {};
  if (token) headers.Authorization = `Bearer ${token}`;
  const origin = await resolveOrigin();
  if (origin === null) return { ok: false, error: NO_SERVER };
  try {
    const response = await transportFetch(`${origin}/api${path}`, { headers });
    if (!response.ok) return { ok: false, error: await requestError(response) };
    return { ok: true, data: await response.blob() };
  } catch (error) {
    return { ok: false, error: networkError(error) };
  }
}

/**
 * URL for the SSE stream. `EventSource` cannot send headers, so the token
 * travels as `?token=` (the server accepts either). A desktop on local IPC
 * has no server URL, so it reaches its own embedded server on loopback.
 */
export async function eventStreamUrl(localFallback: string): Promise<string | null> {
  const token = await readToken();
  if (!token) return null;
  const configured = await getServerUrl();
  const origin = configured ?? (isTauri() ? localFallback : requiresServerUrl() ? null : "");
  if (origin === null) return null;
  return `${origin}/api/events?token=${encodeURIComponent(token)}`;
}

/** Probes an unsaved server address (connect screen) with no bearer token. */
export async function httpProbe(origin: string, path: string): Promise<CommandResult<unknown>> {
  try {
    const response = await transportFetch(`${origin}/api${path}`, { method: "GET" });
    if (!response.ok) return { ok: false, error: await requestError(response) };
    return { ok: true, data: (await response.json()) as unknown };
  } catch (error) {
    return { ok: false, error: networkError(error) };
  }
}
