import { useEffect, useRef } from "react";
import { X } from "lucide-react";
import { Link } from "react-router-dom";

import { cn } from "@/shared/lib/utils";
import type { OpenTab } from "./useOpenApps";

interface AppTabsProps {
  tabs: OpenTab[];
  activeId: string | null;
  onClose: (id: string) => void;
}

/** One chip per open app; middle-click or ✕ closes. Scrolls sideways when full. */
export function AppTabs({ tabs, activeId, onClose }: AppTabsProps) {
  const activeRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    activeRef.current?.scrollIntoView({ block: "nearest", inline: "nearest" });
  }, [activeId]);

  return (
    <nav aria-label="Open apps" className="sidebar-scroll flex min-w-0 flex-1 items-center gap-1 overflow-x-auto px-1">
      {tabs.map(({ app, path }) => {
        const active = app.id === activeId;
        const Icon = app.icon;
        return (
          <div
            key={app.id}
            ref={active ? activeRef : undefined}
            onAuxClick={(event) => {
              if (event.button !== 1) return;
              event.preventDefault();
              onClose(app.id);
            }}
            className={cn(
              "group flex h-9 shrink-0 items-center rounded-md text-sm text-muted-foreground transition-colors hover:bg-foreground/5 hover:text-foreground",
              active && "bg-card font-medium text-foreground shadow-card hover:bg-card",
            )}
          >
            <Link
              to={path}
              aria-current={active ? "page" : undefined}
              className="flex h-full items-center gap-2 rounded-md pr-1 pl-3 outline-none focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-inset"
            >
              <Icon className={cn("size-4 shrink-0", active && "text-primary")} aria-hidden="true" />
              {app.label}
            </Link>
            <button
              type="button"
              aria-label={`Close ${app.label}`}
              title={`Close ${app.label}`}
              onClick={() => onClose(app.id)}
              className={cn(
                "mr-1.5 flex size-6 items-center justify-center rounded-sm opacity-0 transition-opacity outline-none group-hover:opacity-100 hover:bg-foreground/10 focus-visible:opacity-100 focus-visible:ring-2 focus-visible:ring-ring pointer-coarse:opacity-100",
                active && "opacity-60",
              )}
            >
              <X className="size-3.5" aria-hidden="true" />
            </button>
          </div>
        );
      })}
    </nav>
  );
}
