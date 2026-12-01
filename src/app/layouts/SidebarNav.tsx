import { useEffect, useMemo, useState } from "react";
import { useLocation } from "react-router-dom";
import { ChevronRight, Search } from "lucide-react";

import { useAuth } from "@/features/auth/providers/AuthProvider";
import { Button } from "@/shared/components/ui/button";
import { Input } from "@/shared/components/ui/input";
import { cn } from "@/shared/lib/utils";
import { navGroupsForRole } from "./sidebar-nav";
import { NavItemRow, isPathActive } from "./sidebar-nav-row";
import { useNavBadges } from "./useNavBadges";
import { persistExpanded, readExpanded } from "./sidebar-nav-storage";

/** Role-filtered, searchable navigation shared by the desktop sidebar and mobile sheet. */
export function SidebarNav({ onNavigate, className }: { onNavigate?: () => void; className?: string }) {
  const { user } = useAuth();
  const location = useLocation();
  const [query, setQuery] = useState("");
  const [expanded, setExpanded] = useState(readExpanded);
  const groups = useMemo(() => navGroupsForRole(user?.role), [user?.role]);
  const badges = useNavBadges(useMemo(() => groups.flatMap((group) => group.items), [groups]));
  const term = query.trim().toLowerCase();

  useEffect(() => {
    const activeGroup = groups.find((group) =>
      group.items.some((item) => isPathActive(location.pathname, item.to)),
    );
    if (!activeGroup) return;
    setExpanded({ [activeGroup.label]: true });
  }, [groups, location.pathname]);

  useEffect(() => persistExpanded(expanded), [expanded]);

  const visibleGroups = useMemo(() => {
    if (!term) return groups;
    return groups
      .map((group) => {
        if (group.label.toLowerCase().includes(term)) return group;
        return {
          ...group,
          items: group.items.filter(
            (item) =>
              item.label.toLowerCase().includes(term) || item.shortLabel.toLowerCase().includes(term),
          ),
        };
      })
      .filter((group) => group.items.length > 0);
  }, [groups, term]);

  function toggle(label: string) {
    setExpanded((current) => (current[label] ? {} : { [label]: true }));
  }

  return (
    <nav
      className={cn("sidebar-scroll flex-1 space-y-2 overflow-y-auto p-3", className)}
      aria-label="Main navigation"
    >
      <div className="px-1 pb-1">
        <div className="relative">
          <Search
            className="pointer-events-none absolute left-2.5 top-1/2 size-3.5 -translate-y-1/2 text-muted-foreground"
            aria-hidden="true"
          />
          <Input
            value={query}
            onChange={(event) => setQuery(event.target.value)}
            onKeyDown={(event) => {
              if (event.key === "Escape") setQuery("");
            }}
            placeholder="Filter navigation"
            className="h-8 pl-8 pr-12 text-sm"
            aria-label="Filter navigation"
            title="Type to filter sections · Ctrl/⌘+K opens global search"
          />
          <kbd className="pointer-events-none absolute right-2 top-1/2 -translate-y-1/2 rounded border bg-muted/60 px-1 py-0.5 text-[10px] font-normal text-muted-foreground">
            ⌘K
          </kbd>
        </div>
      </div>

      {visibleGroups.length === 0 && (
        <p className="px-3 py-4 text-xs text-muted-foreground">No matching sections.</p>
      )}

      {visibleGroups.map((group) => {
        if (group.items.length === 1) {
          return (
            <NavItemRow
              key={`${group.label}:${group.items[0].to}`}
              item={group.items[0]}
              child={false}
              onNavigate={onNavigate}
              badge={badges[group.items[0].to]}
            />
          );
        }
        const GroupIcon = group.icon;
        const open = term.length > 0 || expanded[group.label] === true;
        const hiddenBadge = !open && group.items.some((item) => (badges[item.to] ?? 0) > 0);
        return (
          <div key={group.label} className="space-y-0.5">
            <Button
              variant="ghost"
              size="sm"
              onClick={() => toggle(group.label)}
              aria-expanded={open}
              className="h-9 w-full justify-start px-3 text-sm font-medium"
            >
              <GroupIcon className="size-4 shrink-0" aria-hidden="true" />
              <span className="truncate">{group.label}</span>
              {hiddenBadge && <span className="size-2 shrink-0 rounded-full bg-destructive" aria-label="Needs attention" />}
              <ChevronRight
                className={cn("ml-auto size-4 shrink-0 transition-transform duration-150", open && "rotate-90")}
                aria-hidden="true"
              />
            </Button>
            {open && (
              <div className="space-y-0.5">
                {group.items.map((item) => (
                  <NavItemRow
                    key={`${group.label}:${item.to}`}
                    item={item}
                    child
                    onNavigate={onNavigate}
                    badge={badges[item.to]}
                  />
                ))}
              </div>
            )}
          </div>
        );
      })}
    </nav>
  );
}
