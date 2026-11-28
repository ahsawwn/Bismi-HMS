import { NavLink } from "react-router-dom";

import { useAuth } from "@/features/auth/providers/AuthProvider";
import { usePharmacyLowStock } from "@/features/pharmacy/hooks/usePharmacy";
import { Badge } from "@/shared/components/ui/badge";
import { cn } from "@/shared/lib/utils";
import { navGroupsForRole } from "./sidebar-nav";

/** Role-filtered, grouped navigation shared by the desktop sidebar and mobile sheet. */
export function SidebarNav({ onNavigate, className }: { onNavigate?: () => void; className?: string }) {
  const { user } = useAuth();
  const groups = navGroupsForRole(user?.role);
  const showsPharmacy = groups.some((group) => group.items.some((item) => item.to === "/pharmacy"));
  const lowStock = usePharmacyLowStock(showsPharmacy);

  return (
    <nav className={cn("sidebar-scroll flex-1 space-y-3 overflow-y-auto p-3", className)} aria-label="Main navigation">
      {groups.map((group) => (
        <div key={group.label} className="space-y-0.5">
          <p className="px-3 py-2 text-xs font-medium tracking-wider text-muted-foreground uppercase">
            {group.label}
          </p>
          {group.items.map((item) => {
            const Icon = item.icon;
            return (
              <NavLink
                key={`${group.label}:${item.to}`}
                to={item.to}
                end={item.to === "/"}
                onClick={onNavigate}
                className={({ isActive }) =>
                  cn(
                    "flex h-9 items-center gap-3 rounded-md px-3 text-sm font-medium text-sidebar-foreground transition-colors duration-150 hover:bg-sidebar-accent hover:text-sidebar-accent-foreground focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-sidebar-ring",
                    isActive && "bg-sidebar-accent text-sidebar-accent-foreground",
                  )
                }
              >
                <Icon className="size-4 shrink-0" aria-hidden="true" />
                <span className="truncate">{item.label}</span>
                {item.to === "/pharmacy" && Boolean(lowStock.data) && (
                  <Badge variant="destructive" className="ml-auto px-1.5 py-0 tabular">
                    {lowStock.data}
                  </Badge>
                )}
              </NavLink>
            );
          })}
        </div>
      ))}
    </nav>
  );
}
