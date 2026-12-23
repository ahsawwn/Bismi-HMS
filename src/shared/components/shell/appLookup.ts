import { canUserAccess } from "@/features/auth/lib/roles";
import type { Role, SessionUser } from "@/features/auth/schemas/authSchema";
import { APPS, type AppDef, type AppPage } from "./appRegistry";

/** Dock order per role; anything the user cannot open is dropped. */
const DOCK: Partial<Record<Role, readonly string[]>> = {
  admin: ["reception", "patients", "doctor", "lab", "pharmacy", "finance", "chat", "admin"],
  reception: ["reception", "patients", "lab", "pharmacy", "finance", "tasks", "chat"],
  doctor: ["doctor", "patients", "lab", "iv-board", "ot", "tasks", "chat"],
  lab: ["lab", "blood-bank", "chat", "my-roster"],
  pharmacy: ["pharmacy", "chat", "my-roster"],
  accountant: ["finance", "chat"],
};

type User = SessionUser | null | undefined;

export function pagesForUser(app: AppDef, user: User): AppPage[] {
  return app.pages.filter((page) => canUserAccess(user, page.to));
}

/** Where the app opens for this user, or null when no page of it is allowed. */
export function appRoute(app: AppDef, user: User): string | null {
  return pagesForUser(app, user)[0]?.to ?? null;
}

export function appsForUser(user: User): AppDef[] {
  if (!user) return [];
  return APPS.filter((app) => (!app.roles || app.roles.includes(user.role)) && appRoute(app, user) !== null);
}

export function dockAppsForUser(user: User): AppDef[] {
  const apps = appsForUser(user);
  return (user ? (DOCK[user.role] ?? []) : []).flatMap((id) => apps.find((app) => app.id === id) ?? []);
}

export function findApp(id: string): AppDef | undefined {
  return APPS.find((app) => app.id === id);
}

/** The app and page a URL belongs to; the longest matching route wins (`/labs/tests` over `/labs`). */
export function matchApp(pathname: string): { app: AppDef; page: AppPage } | null {
  let best: { app: AppDef; page: AppPage } | null = null;
  for (const app of APPS) {
    for (const page of app.pages) {
      if (pathname !== page.to && !pathname.startsWith(`${page.to}/`)) continue;
      if (!best || page.to.length > best.page.to.length) best = { app, page };
    }
  }
  return best;
}
