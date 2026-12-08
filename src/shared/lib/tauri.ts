import { invoke } from "@tauri-apps/api/core";

export interface CommandError {
  code: string;
  message: string;
  patientIds?: number[];
  /** Structured detail from `AppError::WithData` (e.g. SHIFT_ALREADY_OPEN). */
  data?: Record<string, unknown>;
}

export type CommandResult<T> =
  | { ok: true; data: T }
  | { ok: false; error: CommandError };

export function isTauri(): boolean {
  return typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null;
}

function normalizeError(error: unknown): CommandError {
  if (isRecord(error)) {
    const code = error.code;
    const message = error.message;
    const patientIds = Array.isArray(error.patientIds)
      ? error.patientIds.filter((id): id is number => typeof id === "number")
      : undefined;
    return {
      code: typeof code === "string" ? code : "UNKNOWN_ERROR",
      message: typeof message === "string" ? message : "Unexpected Tauri error",
      ...(patientIds && patientIds.length > 0 ? { patientIds } : {}),
      ...(isRecord(error.data) ? { data: error.data } : {}),
    };
  }

  return {
    code: "UNKNOWN_ERROR",
    message: typeof error === "string" ? error : "Unexpected Tauri error",
  };
}

function snakeToCamel(key: string): string {
  return key.replace(/_([a-z0-9])/g, (_, letter: string) => letter.toUpperCase());
}

/**
 * Tauri v2 exposes Rust command parameters as camelCase keys (`businessDate`),
 * while feature APIs use the wire format's snake_case. The HTTP dispatcher
 * already accepts both; add camelCase aliases here so one payload works through
 * either door without changing every feature API.
 */
export function withCommandAliases(value: unknown): unknown {
  if (Array.isArray(value)) return value.map(withCommandAliases);
  if (typeof value !== "object" || value === null) return value;
  const result: Record<string, unknown> = {};
  for (const [key, item] of Object.entries(value)) {
    const normalized = withCommandAliases(item);
    result[key] = normalized;
    const camel = snakeToCamel(key);
    if (camel !== key && !(camel in result)) result[camel] = normalized;
  }
  return result;
}

export async function invokeCommand<T>(
  command: string,
  args?: Record<string, unknown>,
): Promise<CommandResult<T>> {
  try {
    const data = await invoke<T>(command, withCommandAliases(args) as Record<string, unknown> | undefined);
    return { ok: true, data };
  } catch (error) {
    return { ok: false, error: normalizeError(error) };
  }
}
