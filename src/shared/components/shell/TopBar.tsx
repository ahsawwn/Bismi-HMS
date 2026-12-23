import { HeartPulse } from "lucide-react";
import { Link } from "react-router-dom";

import { NotificationBell } from "@/features/notifications/components/NotificationBell";
import { CommandPalette } from "@/features/search/components/CommandPalette";
import { ThemeToggle } from "@/shared/components/ui/theme-toggle";
import { HOSPITAL_NAME } from "@/shared/lib/brand";
import { AccountMenu } from "./AccountMenu";
import { AppTabs } from "./AppTabs";
import { HOME_PATH, type OpenTab } from "./useOpenApps";

interface TopBarProps {
  tabs: OpenTab[];
  activeId: string | null;
  onClose: (id: string) => void;
}

/** 56px (48px on short screens) desktop bar: hospital name → home, open apps, search / alerts / account. Phones use MobileHeader. */
export function TopBar({ tabs, activeId, onClose }: TopBarProps) {
  return (
    <header className="glass safe-top z-30 hidden shrink-0 border-b md:block">
      <div className="flex h-14 short:h-12 items-center gap-3 px-4">
        <Link
          to={HOME_PATH}
          title="Home (Ctrl+B)"
          className="flex shrink-0 items-center gap-2 rounded-md py-1 pr-2 outline-none focus-visible:ring-2 focus-visible:ring-ring"
        >
          <span className="flex size-8 items-center justify-center rounded-md bg-primary text-primary-foreground">
            <HeartPulse className="size-4.5" aria-hidden="true" />
          </span>
          <span className="text-sm font-semibold tracking-tight whitespace-nowrap">{HOSPITAL_NAME}</span>
          <span className="sr-only">Home</span>
        </Link>
        <AppTabs tabs={tabs} activeId={activeId} onClose={onClose} />
        <div className="flex shrink-0 items-center gap-1.5">
          <CommandPalette />
          <NotificationBell />
          <ThemeToggle />
          <AccountMenu />
        </div>
      </div>
    </header>
  );
}
