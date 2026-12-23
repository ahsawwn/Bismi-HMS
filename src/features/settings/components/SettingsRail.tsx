import { useEffect, useRef } from "react";
import { NavLink, useLocation } from "react-router-dom";

import { cn } from "@/shared/lib/utils";
import { SETTINGS_GROUPS, SETTINGS_TABS, type SettingsTab } from "../settings-tabs";

function RailItem({ tab }: { tab: SettingsTab }) {
  const Icon = tab.icon;
  return (
    <NavLink
      to={`/settings/${tab.value}`}
      className={({ isActive }) =>
        cn(
          "relative flex h-9 items-center gap-2.5 rounded-md px-3 text-sm text-muted-foreground transition-colors",
          "hover:bg-muted/50 hover:text-foreground focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none",
          isActive && "bg-primary/10 font-medium text-primary hover:bg-primary/10 hover:text-primary",
        )
      }
    >
      {({ isActive }) => (
        <>
          <span
            aria-hidden="true"
            className={cn(
              "absolute left-1 size-1 rounded-full bg-primary transition-opacity",
              isActive ? "opacity-100" : "opacity-0",
            )}
          />
          <Icon className="size-4 shrink-0" aria-hidden="true" />
          <span className="truncate">{tab.label}</span>
        </>
      )}
    </NavLink>
  );
}

/** Desktop: grouped, sticky left rail. */
export function SettingsRail() {
  return (
    <nav
      aria-label="Settings sections"
      className="sidebar-scroll sticky top-6 hidden self-start max-h-[calc(100dvh-13.75rem)] short:max-h-[calc(100dvh-10rem)] w-64 shrink-0 overflow-y-auto pb-6 md:block"
    >
      {SETTINGS_GROUPS.map((group, index) => (
        <div key={group}>
          <p
            className={cn(
              "px-3 py-2 text-xs font-medium tracking-wider text-muted-foreground uppercase",
              index > 0 && "mt-4",
            )}
          >
            {group}
          </p>
          <div className="flex flex-col gap-0.5">
            {SETTINGS_TABS.filter((t) => t.group === group).map((tab) => (
              <RailItem key={tab.value} tab={tab} />
            ))}
          </div>
        </div>
      ))}
    </nav>
  );
}

/** Mobile (<md): sticky, horizontally scrollable pill row. */
export function SettingsPills() {
  const ref = useRef<HTMLElement>(null);
  const { pathname } = useLocation();

  // Keep the active pill visible when the tab changes (deep links land far right).
  useEffect(() => {
    const nav = ref.current;
    const active = nav?.querySelector<HTMLElement>('a[aria-current="page"]');
    if (!nav || !active) return;
    nav.scrollLeft = active.offsetLeft - (nav.clientWidth - active.offsetWidth) / 2;
  }, [pathname]);

  return (
    <nav
      ref={ref}
      aria-label="Settings sections"
      className="sticky top-14 z-20 -mx-4 overflow-x-auto border-b bg-background px-4 py-2 md:hidden"
    >
      <div className="flex w-max gap-1.5">
        {SETTINGS_TABS.map((tab) => (
          <NavLink
            key={tab.value}
            to={`/settings/${tab.value}`}
            className={({ isActive }) =>
              cn(
                "flex h-8 items-center rounded-full border px-3 text-sm whitespace-nowrap text-muted-foreground transition-colors",
                "hover:bg-muted/50",
                isActive && "border-transparent bg-primary/10 font-medium text-primary",
              )
            }
          >
            {tab.label}
          </NavLink>
        ))}
      </div>
    </nav>
  );
}
