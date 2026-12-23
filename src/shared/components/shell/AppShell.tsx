import { useEffect, type ReactNode } from "react";
import { useLocation, useNavigate } from "react-router-dom";

import { BottomNav, hasBottomNav } from "@/app/layouts/BottomNav";
import { MobileHeader } from "@/app/layouts/MobileHeader";
import type { SessionUser } from "@/features/auth/schemas/authSchema";
import { cn } from "@/shared/lib/utils";
import { AppPages } from "./AppPages";
import { matchApp, pagesForUser } from "./appLookup";
import { Dock } from "./Dock";
import { TopBar } from "./TopBar";
import { useAppBadges } from "./useAppBadges";
import { HOME_PATH, useOpenApps } from "./useOpenApps";

/**
 * Signed-in chrome. Desktop (md+): top bar with app tabs, page pills, dock.
 * Phones keep MobileHeader + BottomNav. The shift gate stays in MainLayout.
 */
export function AppShell({ user, children }: { user: SessionUser; children: ReactNode }) {
  const { tabs, activeId, close } = useOpenApps(user);
  const { byPage, badgeFor } = useAppBadges(user);
  const navigate = useNavigate();
  const { pathname } = useLocation();
  const match = matchApp(pathname);

  useEffect(() => {
    function onKeyDown(event: KeyboardEvent) {
      if ((event.ctrlKey || event.metaKey) && !event.altKey && !event.shiftKey && event.key.toLowerCase() === "b") {
        event.preventDefault();
        navigate(HOME_PATH);
      }
    }
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [navigate]);

  return (
    <div className="flex h-dvh flex-col overflow-hidden bg-background text-foreground">
      <TopBar tabs={tabs} activeId={activeId} onClose={close} />
      {match && <AppPages pages={pagesForUser(match.app, user)} current={match.page.to} badges={byPage} />}
      <main
        className={cn(
          "sidebar-scroll relative min-h-0 flex-1 overflow-x-hidden overflow-y-auto",
          hasBottomNav(user.role) && "pb-[calc(3.5rem+env(safe-area-inset-bottom))] md:pb-0",
        )}
      >
        <MobileHeader />
        {/* Keyed per page, not per URL: tabs and ids inside a page must not remount it. */}
        <div key={match?.page.to ?? pathname} className="animate-fade-in p-4 md:p-6 2xl:p-8 short:p-4">
          {children}
        </div>
      </main>
      <Dock user={user} tabs={tabs} activeId={activeId} badgeFor={badgeFor} />
      <BottomNav />
    </div>
  );
}
