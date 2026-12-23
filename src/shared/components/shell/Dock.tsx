import type { ReactNode } from "react";
import { LayoutGrid, Settings } from "lucide-react";
import { Link } from "react-router-dom";

import { canUserAccess } from "@/features/auth/lib/roles";
import type { SessionUser } from "@/features/auth/schemas/authSchema";
import { Tooltip, TooltipContent, TooltipTrigger } from "@/shared/components/ui/tooltip";
import { cn } from "@/shared/lib/utils";
import { appRoute, dockAppsForUser } from "./appLookup";
import { HOME_PATH, type OpenTab } from "./useOpenApps";

function DockLink({ to, label, color, badge = 0, open, active, children }: {
  to: string;
  label: string;
  color: string;
  badge?: number;
  open?: boolean;
  active?: boolean;
  children: ReactNode;
}) {
  return (
    <Tooltip>
      <TooltipTrigger asChild>
        <Link
          to={to}
          aria-label={badge > 0 ? `${label}, ${badge} need attention` : label}
          aria-current={active ? "page" : undefined}
          className={cn(
            "relative flex size-11 short:size-9 items-center justify-center rounded-lg transition-transform outline-none hover:scale-105 active:scale-95 focus-visible:ring-2 focus-visible:ring-ring motion-reduce:transform-none [&_svg]:size-5.5 short:[&_svg]:size-5",
            color,
          )}
        >
          {children}
          {badge > 0 && (
            <span className="tabular absolute -top-1 -right-1 flex h-4 min-w-4 items-center justify-center rounded-full bg-destructive px-1 text-[10px] font-semibold text-white">
              {badge > 99 ? "99+" : badge}
            </span>
          )}
          {(open || active) && (
            <span
              aria-hidden="true"
              className={cn("absolute -bottom-1.5 short:-bottom-1 size-1 rounded-full bg-muted-foreground", active && "w-3 bg-primary")}
            />
          )}
        </Link>
      </TooltipTrigger>
      <TooltipContent side="top" sideOffset={8}>{label}</TooltipContent>
    </Tooltip>
  );
}

const PLAIN = "bg-foreground/5 text-foreground";

/** 72px (56px on short screens) bottom dock: home grid, the role's main apps, settings. An open app returns to where it was left. */
export function Dock({ user, tabs, activeId, badgeFor }: {
  user: SessionUser;
  tabs: OpenTab[];
  activeId: string | null;
  badgeFor: (appId: string) => number;
}) {
  return (
    <footer className="hidden h-18 short:h-14 shrink-0 items-center justify-center md:flex">
      <nav aria-label="Dock" className="glass flex items-center gap-2.5 rounded-2xl border px-3 py-2 short:py-1.5 shadow-elevated">
        <DockLink to={HOME_PATH} label="All apps" color={PLAIN} active={activeId === null}>
          <LayoutGrid aria-hidden="true" />
        </DockLink>
        <span className="h-8 w-px bg-border" aria-hidden="true" />
        {dockAppsForUser(user).map((app) => {
          const tab = tabs.find((item) => item.app.id === app.id);
          const Icon = app.icon;
          return (
            <DockLink
              key={app.id}
              to={tab?.path ?? appRoute(app, user) ?? HOME_PATH}
              label={app.label}
              color={app.color}
              badge={badgeFor(app.id)}
              open={tab !== undefined}
              active={app.id === activeId}
            >
              <Icon aria-hidden="true" />
            </DockLink>
          );
        })}
        {canUserAccess(user, "/settings") && (
          <>
            <span className="h-8 w-px bg-border" aria-hidden="true" />
            <DockLink to="/settings" label="Settings" color={PLAIN}>
              <Settings aria-hidden="true" />
            </DockLink>
          </>
        )}
      </nav>
    </footer>
  );
}
