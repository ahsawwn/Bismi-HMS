import type { CSSProperties } from "react";

import { useAuth } from "@/features/auth/providers/AuthProvider";
import { PageContainer } from "@/shared/components/layout/PageContainer";
import { appRoute, appsForUser } from "@/shared/components/shell/appLookup";
import { useAppBadges } from "@/shared/components/shell/useAppBadges";
import { AppTile } from "./components/AppTile";
import { HomeHeader } from "./components/HomeHeader";
import { HomeSummary } from "./components/HomeSummary";

/** `/home`: every app this user can open, plus today's figures for their role. */
export default function HomePage() {
  const { user } = useAuth();
  const { badgeFor } = useAppBadges(user);
  if (!user) return null;
  const apps = appsForUser(user);
  // Short screens (Chromebooks) lay the apps out in two rows, so nothing needs scrolling.
  const columns = Math.min(apps.length, Math.max(4, Math.ceil(apps.length / 2)));

  return (
    <PageContainer className="space-y-8">
      <HomeHeader fullName={user.fullName} />
      <nav
        aria-label="Apps"
        style={{ "--home-columns": columns } as CSSProperties}
        className="grid grid-cols-3 gap-4 md:grid-cols-[repeat(3,132px)] md:justify-center md:gap-x-8 md:gap-y-6 min-[90rem]:grid-cols-[repeat(4,132px)] min-[90rem]:gap-x-12 min-[120rem]:grid-cols-[repeat(5,132px)] short:grid-cols-[repeat(var(--home-columns),minmax(0,112px))] short:gap-x-6 short:gap-y-4"
      >
        {apps.map((app) => (
          <AppTile key={app.id} app={app} to={appRoute(app, user) ?? "/home"} badge={badgeFor(app.id)} />
        ))}
      </nav>
      <HomeSummary user={user} />
    </PageContainer>
  );
}
