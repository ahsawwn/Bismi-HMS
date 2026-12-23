import { format } from "date-fns";
import { Search } from "lucide-react";

import { useAuth } from "@/features/auth/providers/AuthProvider";
import { openCommandPalette } from "@/features/search/lib/openCommandPalette";
import { PageContainer } from "@/shared/components/layout/PageContainer";
import { appRoute, appsForUser } from "@/shared/components/shell/appLookup";
import { useAppBadges } from "@/shared/components/shell/useAppBadges";
import { Button } from "@/shared/components/ui/button";
import { AppTile } from "./components/AppTile";
import { HomeSummary } from "./components/HomeSummary";

function greeting(hour: number): string {
  if (hour < 12) return "Good morning";
  return hour < 17 ? "Good afternoon" : "Good evening";
}

/** `/home`: every app this user can open, plus today's figures for their role. */
export default function HomePage() {
  const { user } = useAuth();
  const { badgeFor } = useAppBadges(user);
  if (!user) return null;
  const now = new Date();

  return (
    <PageContainer className="space-y-8">
      <header className="flex items-start justify-between gap-4">
        <div className="space-y-1">
          <h1 className="text-[28px] leading-9 font-semibold">{greeting(now.getHours())}, {user.fullName}</h1>
          <p className="text-muted-foreground">Bismi Complex Hospital · {format(now, "EEEE, d MMMM yyyy")}</p>
        </div>
        <Button variant="outline" size="icon" aria-label="Search" title="Search (Ctrl+K)" onClick={openCommandPalette}>
          <Search />
        </Button>
      </header>
      <nav
        aria-label="Apps"
        className="grid grid-cols-[repeat(2,132px)] justify-center gap-x-8 gap-y-6 md:grid-cols-[repeat(3,132px)] min-[90rem]:grid-cols-[repeat(4,132px)] min-[90rem]:gap-x-12 min-[120rem]:grid-cols-[repeat(5,132px)]"
      >
        {appsForUser(user).map((app) => (
          <AppTile key={app.id} app={app} to={appRoute(app, user) ?? "/home"} badge={badgeFor(app.id)} />
        ))}
      </nav>
      <HomeSummary user={user} />
    </PageContainer>
  );
}
