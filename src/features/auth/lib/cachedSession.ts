import {
  authStatusSchema,
  type AuthStatus,
  type SessionUser,
} from "@/features/auth/schemas/authSchema";

const STATUS_KEY = "bch.auth.status";
const SETUP_KEY = "bch.auth.setupComplete";

function storage(): Storage | null {
  try {
    return window.localStorage;
  } catch {
    return null;
  }
}

/** Synchronous session snapshot so the shell can paint before the network check. */
export function readCachedAuthStatus(): AuthStatus {
  const store = storage();
  if (!store) return { hasUsers: false, currentUser: null, mustChangePassword: false };
  try {
    const raw = store.getItem(STATUS_KEY);
    if (raw) {
      const parsed = authStatusSchema.safeParse(JSON.parse(raw));
      if (parsed.success) return parsed.data;
    }
  } catch {
    // Ignore malformed snapshots; fall back to the setup flag below.
  }
  return {
    hasUsers: store.getItem(SETUP_KEY) === "true",
    currentUser: null,
    mustChangePassword: false,
  };
}

export function writeCachedAuthStatus(status: AuthStatus): void {
  const store = storage();
  if (!store) return;
  store.setItem(STATUS_KEY, JSON.stringify(status));
  if (status.hasUsers) store.setItem(SETUP_KEY, "true");
}

export function writeCachedUser(user: SessionUser | null): void {
  writeCachedAuthStatus({
    hasUsers: true,
    currentUser: user,
    mustChangePassword: false,
  });
}
