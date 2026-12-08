import { NO_SERVER, requestError, resolveOrigin } from "./http";
import { readToken } from "./session";
import type { CommandResult } from "./tauri";
import { DOWNLOAD_TIMEOUT_MS, networkError, transportFetch } from "./transport";

/**
 * Raw-body POST for generated PDFs (`/api/documents/save`). The JSON command
 * bridge would send the bytes as a number array, four times the size.
 */
export async function httpUpload(path: string, bytes: Uint8Array): Promise<CommandResult<unknown>> {
  const token = await readToken();
  const headers: Record<string, string> = { "Content-Type": "application/pdf" };
  if (token) headers.Authorization = `Bearer ${token}`;
  const origin = await resolveOrigin();
  if (origin === null) return { ok: false, error: NO_SERVER };
  try {
    const response = await transportFetch(
      `${origin}/api${path}`,
      { method: "POST", headers, body: new Uint8Array(bytes) },
      DOWNLOAD_TIMEOUT_MS,
    );
    if (!response.ok) return { ok: false, error: await requestError(response) };
    return { ok: true, data: (await response.json()) as unknown };
  } catch (error) {
    return { ok: false, error: networkError(error) };
  }
}
