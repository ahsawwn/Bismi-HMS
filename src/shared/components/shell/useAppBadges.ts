import { useMemo } from "react";

import { useNavBadges } from "@/app/layouts/useNavBadges";
import type { SessionUser } from "@/features/auth/schemas/authSchema";
import { appsForUser, findApp, pagesForUser } from "./appLookup";

/** Attention counts per page route, and summed per app for tiles and the dock. */
export function useAppBadges(user: SessionUser | null) {
  const pages = useMemo(() => appsForUser(user).flatMap((app) => pagesForUser(app, user)), [user]);
  const byPage = useNavBadges(pages);
  const badgeFor = (appId: string) =>
    (findApp(appId)?.pages ?? []).reduce((sum, page) => sum + (byPage[page.to] ?? 0), 0);
  return { byPage, badgeFor };
}
