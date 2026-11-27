import { invoke } from "@tauri-apps/api/core";

export interface CommandError {
  code: string;
  message: string;
  patientIds?: number[];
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
    };
  }

  return {
    code: "UNKNOWN_ERROR",
    message: typeof error === "string" ? error : "Unexpected Tauri error",
  };
}

export async function invokeCommand<T>(
  command: string,
  args?: Record<string, unknown>,
): Promise<CommandResult<T>> {
  try {
    const data = await invoke<T>(command, args);
    return { ok: true, data };
  } catch (error) {
    return { ok: false, error: normalizeError(error) };
  }
}
