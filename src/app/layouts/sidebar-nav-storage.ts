const STORAGE_KEY = "sidebar.expandedGroups";

export type ExpandedGroups = Record<string, boolean>;

export function readExpanded(): ExpandedGroups {
  try {
    const raw = window.localStorage.getItem(STORAGE_KEY);
    if (!raw) return {};
    const parsed: unknown = JSON.parse(raw);
    if (!parsed || typeof parsed !== "object" || Array.isArray(parsed)) return {};
    return Object.fromEntries(
      Object.entries(parsed).filter((entry): entry is [string, boolean] => typeof entry[1] === "boolean"),
    );
  } catch {
    return {};
  }
}

export function persistExpanded(expanded: ExpandedGroups): void {
  try {
    window.localStorage.setItem(STORAGE_KEY, JSON.stringify(expanded));
  } catch {
    // Persisting expansion is cosmetic; ignore unavailable storage.
  }
}
