/**
 * Client-side cache of a user's last 200 name/drug picks, in localStorage.
 * Lets the dropdown show "Recent" matches at 0ms, before the debounced
 * server search (which also ranks the same user's `search_history` first)
 * has a chance to answer. Best-effort: a storage failure never breaks typing.
 */

export type RecentEntry = { id: number; label: string };

const MAX_ENTRIES = 200;

function storageKey(userId: number, kind: "name" | "drug"): string {
  return `bch:recents:${kind}:${userId}`;
}

function readAll(userId: number, kind: "name" | "drug"): RecentEntry[] {
  try {
    const raw = localStorage.getItem(storageKey(userId, kind));
    const parsed: unknown = raw ? JSON.parse(raw) : [];
    return Array.isArray(parsed) ? (parsed as RecentEntry[]) : [];
  } catch {
    return [];
  }
}

export function recordRecent(userId: number, kind: "name" | "drug", id: number, label: string): void {
  if (!userId) return;
  try {
    const rest = readAll(userId, kind).filter((entry) => entry.id !== id);
    const next = [{ id, label }, ...rest].slice(0, MAX_ENTRIES);
    localStorage.setItem(storageKey(userId, kind), JSON.stringify(next));
  } catch {
    // Storage can be full or disabled; recents are a nicety, not a requirement.
  }
}

/** This user's recent picks whose label starts with `prefix` (case-insensitive). */
export function recentMatches(userId: number, kind: "name" | "drug", prefix: string, limit = 3): RecentEntry[] {
  const needle = prefix.trim().toLowerCase();
  if (!userId || !needle) return [];
  return readAll(userId, kind)
    .filter((entry) => entry.label.toLowerCase().startsWith(needle))
    .slice(0, limit);
}

/** The user's most-used picks overall, for the empty-state list. */
export function recentTop(userId: number, kind: "name" | "drug", limit = 10): RecentEntry[] {
  if (!userId) return [];
  return readAll(userId, kind).slice(0, limit);
}
