import { useMemo } from "react";
import { NavLink, useLocation } from "react-router-dom";

import { useAuth } from "@/features/auth/providers/AuthProvider";
import { usePharmacyLowStock } from "@/features/pharmacy/hooks/usePharmacy";
import { Tooltip, TooltipContent, TooltipTrigger } from "@/shared/components/ui/tooltip";
import { cn } from "@/shared/lib/utils";
import { navGroupsForRole, type NavItem } from "./sidebar-nav";
import { isSelected } from "./sidebar-nav-row";

const iconRow =
  "relative mx-auto flex size-10 items-center justify-center rounded-md text-sidebar-foreground transition-colors duration-150 hover:bg-sidebar-accent hover:text-sidebar-accent-foreground focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-sidebar-ring";

/** Icon-only navigation for the collapsed desktop sidebar; group headers are hidden. */
export function SidebarNavCollapsed() {
  const { user } = useAuth();
  const { pathname } = useLocation();
  const items = useMemo(() => {
    const seen = new Set<string>();
    return navGroupsForRole(user?.role)
      .flatMap((group) => group.items)
      .filter((item) => !seen.has(item.to) && Boolean(seen.add(item.to)));
  }, [user?.role]);
  const lowStock = usePharmacyLowStock(items.some((item) => item.to === "/pharmacy"));

  return (
    <nav className="sidebar-scroll flex-1 space-y-1 overflow-y-auto py-3" aria-label="Main navigation">
      {items.map((item) => (
        <CollapsedItem
          key={item.to}
          item={item}
          active={isSelected(pathname, item)}
          badge={item.to === "/pharmacy" && Boolean(lowStock.data)}
        />
      ))}
    </nav>
  );
}

function CollapsedItem({ item, active, badge }: { item: NavItem; active: boolean; badge: boolean }) {
  const Icon = item.icon;
  const label = item.comingSoon ? `${item.label} (soon)` : item.label;
  const content = <Icon className="size-4 shrink-0" aria-hidden="true" />;

  return (
    <Tooltip>
      <TooltipTrigger asChild>
        {item.comingSoon ? (
          <span className={cn(iconRow, "cursor-not-allowed opacity-50")} aria-disabled="true" aria-label={label} tabIndex={0}>
            {content}
          </span>
        ) : (
          <NavLink
            to={item.to}
            end={item.to === "/"}
            aria-label={label}
            aria-current={active ? "page" : undefined}
            className={cn(iconRow, active && "bg-primary/10 text-primary hover:bg-primary/10 hover:text-primary")}
          >
            {content}
            {badge && <span className="absolute right-1.5 top-1.5 size-2 rounded-full bg-destructive" aria-hidden="true" />}
          </NavLink>
        )}
      </TooltipTrigger>
      <TooltipContent side="right" sideOffset={8}>
        {label}
      </TooltipContent>
    </Tooltip>
  );
}
