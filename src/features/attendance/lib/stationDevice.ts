import { useSyncExternalStore } from "react";

/**
 * Which attendance station this browser/PC is (`reception_pc_1`, …). It is a
 * per-machine choice, so it lives in this machine's localStorage, not in the
 * shared settings table.
 */
const KEY = "attendance.deviceId";
export const DEFAULT_DEVICE_ID = "reception_pc_1";
export const DEVICE_ID_PATTERN = /^[a-z0-9_-]{1,40}$/;

const listeners = new Set<() => void>();

function read(): string {
  try {
    const stored = window.localStorage.getItem(KEY)?.trim().toLowerCase();
    return stored && DEVICE_ID_PATTERN.test(stored) ? stored : DEFAULT_DEVICE_ID;
  } catch {
    return DEFAULT_DEVICE_ID; // storage blocked: one shared default
  }
}

export function setStationDeviceId(value: string): void {
  const next = value.trim().toLowerCase();
  if (!DEVICE_ID_PATTERN.test(next)) throw new Error("Use 1–40 letters, digits, '-' or '_'");
  window.localStorage.setItem(KEY, next);
  for (const listener of listeners) listener();
}

function subscribe(listener: () => void) {
  listeners.add(listener);
  return () => listeners.delete(listener);
}

export function useStationDeviceId(): string {
  return useSyncExternalStore(subscribe, read, () => DEFAULT_DEVICE_ID);
}

/** "reception_pc_1" → "Reception PC 1". */
export function deviceLabel(deviceId: string): string {
  return deviceId
    .split(/[_-]/)
    .filter(Boolean)
    .map((part) => (part === "pc" ? "PC" : part.charAt(0).toUpperCase() + part.slice(1)))
    .join(" ");
}
