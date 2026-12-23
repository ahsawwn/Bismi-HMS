import { Link } from "react-router-dom";

import { cn } from "@/shared/lib/utils";
import type { AppPage } from "./appRegistry";

interface AppPagesProps {
  pages: AppPage[];
  current: string;
  badges: Record<string, number>;
}

/** Pills for the pages inside the open app; hidden when the app has just one. */
export function AppPages({ pages, current, badges }: AppPagesProps) {
  if (pages.length < 2) return null;
  return (
    <nav aria-label="Pages in this app" className="sidebar-scroll hidden shrink-0 overflow-x-auto border-b bg-card md:block">
      <div className="mx-auto flex h-11 short:h-9.5 w-max items-center gap-1 px-4">
        {pages.map(({ to, label, icon: Icon }) => {
          const active = to === current;
          const badge = badges[to] ?? 0;
          return (
            <Link
              key={to}
              to={to}
              aria-current={active ? "page" : undefined}
              className={cn(
                "flex h-8 short:h-7 items-center gap-1.5 rounded-full px-3 text-sm whitespace-nowrap text-muted-foreground transition-colors outline-none hover:bg-muted hover:text-foreground focus-visible:ring-2 focus-visible:ring-ring",
                active && "bg-primary/10 font-medium text-primary hover:bg-primary/10 hover:text-primary",
              )}
            >
              <Icon className="size-4" aria-hidden="true" />
              {label}
              {badge > 0 && (
                <span className="tabular rounded-full bg-destructive px-1.5 text-[11px] font-medium text-white">
                  {badge > 99 ? "99+" : badge}
                </span>
              )}
            </Link>
          );
        })}
      </div>
    </nav>
  );
}
