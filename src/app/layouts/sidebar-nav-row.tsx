import { NavLink, useLocation } from "react-router-dom";

import { Badge } from "@/shared/components/ui/badge";
import { Button } from "@/shared/components/ui/button";
import { cn } from "@/shared/lib/utils";
import type { NavItem } from "./sidebar-nav";

export function isPathActive(pathname: string, to: string): boolean {
  const path = pathname.replace(/\/+$/, "") || "/";
  if (to === "/") return path === "/";
  return path === to || path.startsWith(`${to}/`);
}

/** Exact match only, plus explicit detail routes; never a sibling prefix. */
export function isSelected(pathname: string, item: NavItem): boolean {
  const path = pathname.replace(/\/+$/, "") || "/";
  return (
    path === item.to ||
    (item.detailPaths ?? []).some((prefix) => path === prefix || path.startsWith(`${prefix}/`))
  );
}

export function NavItemRow({
  item,
  child,
  onNavigate,
  badge = 0,
}: {
  item: NavItem;
  child: boolean;
  onNavigate?: () => void;
  badge?: number;
}) {
  const Icon = item.icon;
  const { pathname } = useLocation();
  const active = isSelected(pathname, item);
  const rowClass = cn(
    "flex items-center gap-3 rounded-md text-sm text-sidebar-foreground transition-colors duration-150 hover:bg-sidebar-accent hover:text-sidebar-accent-foreground focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-sidebar-ring",
    child ? "h-8 pl-10 pr-3" : "h-9 px-3 font-medium",
    active && "bg-primary/10 font-medium text-primary hover:bg-primary/10 hover:text-primary",
  );
  const trailing = (
    <>
      {badge > 0 && (
        <Badge variant="destructive" className="ml-auto px-1.5 py-0 tabular">
          {badge > 99 ? "99+" : badge}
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
      className={rowClass}
      aria-current={active ? "page" : undefined}
    >
      <Icon className="size-4 shrink-0" aria-hidden="true" />
      <span className="truncate">{item.label}</span>
      {active && badge === 0 ? (
        <span className="ml-auto size-1 rounded-full bg-primary" aria-hidden="true" />
      ) : (
        trailing
      )}
    </NavLink>
  );
}
