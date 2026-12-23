import { useEffect, useState } from "react";
import { useLocation, useNavigate, useNavigationType } from "react-router-dom";
import { z } from "zod";

import { canUserAccess } from "@/features/auth/lib/roles";
import type { SessionUser } from "@/features/auth/schemas/authSchema";
import { findApp, matchApp } from "./appLookup";
import type { AppDef } from "./appRegistry";

export const HOME_PATH = "/home";

/** `path` is the last place visited inside the app, so its tab returns there. */
const openAppsSchema = z.array(z.object({ id: z.string(), path: z.string().startsWith("/") }));
type OpenApps = z.infer<typeof openAppsSchema>;

export interface OpenTab {
  app: AppDef;
  path: string;
}

function read(key: string): OpenApps {
  try {
    return openAppsSchema.catch([]).parse(JSON.parse(window.localStorage.getItem(key) ?? "[]"));
  } catch {
    return [];
  }
}

/**
 * Open app tabs, kept per user because PCs are shared. Visiting any route of an
 * app opens its tab. Closing the active tab navigates first and drops the tab on
 * arrival, so "Keep editing" on an unsaved form also keeps the tab.
 */
export function useOpenApps(user: SessionUser) {
  const key = `shell.openApps.${user.id}`;
  const [open, setOpen] = useState(() => read(key));
  const { pathname, search, state } = useLocation();
  const navigationType = useNavigationType();
  const navigate = useNavigate();
  const activeId = matchApp(pathname)?.app.id ?? null;
  // Only on the closing navigation itself: Back and reload replay the same state.
  const closing: unknown = navigationType === "POP" ? null : state?.closeApp;

  useEffect(() => {
    setOpen((current) => {
      const kept = current.filter((item) => item.id !== closing);
      if (!activeId) return kept;
      const entry = { id: activeId, path: pathname + search };
      return kept.some((item) => item.id === activeId)
        ? kept.map((item) => (item.id === activeId ? entry : item))
        : [...kept, entry];
    });
  }, [activeId, pathname, search, closing]);

  useEffect(() => {
    try {
      window.localStorage.setItem(key, JSON.stringify(open));
    } catch {
      // Open tabs are a convenience; ignore unavailable storage.
    }
  }, [key, open]);

  const tabs = open.flatMap<OpenTab>(({ id, path }) => {
    const app = findApp(id);
    return app && canUserAccess(user, path.split("?")[0]) ? [{ app, path }] : [];
  });

  function close(id: string) {
    if (id !== activeId) {
      setOpen((current) => current.filter((item) => item.id !== id));
      return;
    }
    const index = tabs.findIndex((tab) => tab.app.id === id);
    const next = tabs[index - 1] ?? tabs[index + 1];
    navigate(next?.path ?? HOME_PATH, { state: { closeApp: id } });
  }

  return { tabs, activeId, close };
}
