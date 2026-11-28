import { useEffect, useMemo, useState } from "react";
import { NavLink, useLocation } from "react-router-dom";
import { ChevronRight, Search } from "lucide-react";

import { useAuth } from "@/features/auth/providers/AuthProvider";
import { usePharmacyLowStock } from "@/features/pharmacy/hooks/usePharmacy";
import { Badge } from "@/shared/components/ui/badge";
import { Button } from "@/shared/components/ui/button";
import { Input } from "@/shared/components/ui/input";
import { cn } from "@/shared/lib/utils";
import { navGroupsForRole, type NavItem } from "./sidebar-nav";

const STORAGE_KEY = "sidebar.expandedGroups";

function readExpanded(): Record<string, boolean> {
  try {
    const raw = window.localStorage.getItem(STORAGE_KEY);
    if (!raw) return {};
    const parsed: unknown = JSON.parse(raw);
    if (!parsed || typeof parsed !== "object" || Array.isArray(parsed)) return {};
    return Object.fromEntries(
      Object.entries(parsed).filter((entry): entry is [string, boolean] => typeof entry[1] === "boolean"),
    );
  } catch {
    return {};
  }
}

function isPathActive(pathname: string, to: string): boolean {
  const path = pathname.replace(/\/+$/, "") || "/";
  if (to === "/") return path === "/";
  return path === to || path.startsWith(`${to}/`);
}

interface RowProps {
  item: NavItem;
  child: boolean;
  onNavigate?: () => void;
  lowStock: number | undefined;
}

function NavItemRow({ item, child, onNavigate, lowStock }: RowProps) {
  const Icon = item.icon;
  const rowClass = cn(
    "flex items-center gap-3 rounded-md text-sm text-sidebar-foreground transition-colors duration-150 hover:bg-sidebar-accent hover:text-sidebar-accent-foreground focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-sidebar-ring",
    child ? "h-8 pl-10 pr-3" : "h-9 px-3 font-medium",
  );
  const trailing = (
    <>
      {item.to === "/pharmacy" && Boolean(lowStock) && (
        <Badge variant="destructive" className="ml-auto px-1.5 py-0 tabular">
          {lowStock}
        </Badge>
      )}
      {item.comingSoon && (
        <Badge variant="secondary" className="ml-auto px-1.5 py-0 text-[10px]">
          Soon
        </Badge>
      )}
    </>
  );

  if (item.comingSoon) {
    return (
      <Button
        variant="ghost"
        size="sm"
        disabled
        className={cn(rowClass, "w-full justify-start opacity-60")}
        title="Available in a later release"
      >
        <Icon className="size-4 shrink-0" aria-hidden="true" />
        <span className="truncate">{item.label}</span>
        {trailing}
      </Button>
    );
  }

  return (
    <NavLink
      to={item.to}
      end={item.to === "/"}
      onClick={onNavigate}
      className={({ isActive }) =>
        cn(
          rowClass,
          isActive && "bg-primary/10 font-medium text-primary hover:bg-primary/10 hover:text-primary",
        )
      }
    >
      {({ isActive }) => (
        <>
          <Icon className="size-4 shrink-0" aria-hidden="true" />
          <span className="truncate">{item.label}</span>
          {isActive && <span className="ml-auto size-1 rounded-full bg-primary" aria-hidden="true" />}
          {!isActive && trailing}
        </>
      )}
    </NavLink>
  );
}

/** Role-filtered, searchable navigation shared by the desktop sidebar and mobile sheet. */
export function SidebarNav({ onNavigate, className }: { onNavigate?: () => void; className?: string }) {
  const { user } = useAuth();
  const location = useLocation();
  const [query, setQuery] = useState("");
  const [expanded, setExpanded] = useState<Record<string, boolean>>(readExpanded);
  const groups = useMemo(() => navGroupsForRole(user?.role), [user?.role]);
  const showsPharmacy = groups.some((group) => group.items.some((item) => item.to === "/pharmacy"));
  const lowStock = usePharmacyLowStock(showsPharmacy);
  const term = query.trim().toLowerCase();

  useEffect(() => {
    const activeGroup = groups.find((group) =>
      group.items.some((item) => isPathActive(location.pathname, item.to)),
    );
    if (!activeGroup) return;
    setExpanded((current) =>
      current[activeGroup.label] ? current : { ...current, [activeGroup.label]: true },
    );
  }, [groups, location.pathname]);

  useEffect(() => {
    try {
      window.localStorage.setItem(STORAGE_KEY, JSON.stringify(expanded));
    } catch {
      // Persisting expansion is cosmetic; ignore unavailable storage.
    }
  }, [expanded]);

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
    setExpanded((current) => ({ ...current, [label]: !current[label] }));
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
              lowStock={lowStock.data}
            />
          );
        }
        const GroupIcon = group.icon;
        const open = term.length > 0 || expanded[group.label] === true;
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
                    lowStock={lowStock.data}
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
