import { NavLink, useNavigate } from "react-router-dom";
import { LogOut } from "lucide-react";
import { toast } from "sonner";

import { useLogout } from "@/features/auth/hooks/useAuth";
import { canAccess, rolesForPath } from "@/features/auth/lib/roles";
import { useAuth } from "@/features/auth/providers/AuthProvider";
import { ConnectionDialog } from "@/features/settings/components/ConnectionDialog";
import { usePharmacyLowStock } from "@/features/pharmacy/hooks/usePharmacy";
import { CommandPalette } from "@/features/search/components/CommandPalette";
import { Badge } from "@/shared/components/ui/badge";
import { Button } from "@/shared/components/ui/button";
import { ThemeToggle } from "@/shared/components/ui/theme-toggle";
import { cn } from "@/shared/lib/utils";
import { NAV_SECTIONS, SETTINGS_ITEMS, type NavItem } from "./navigation";

export function Sidebar() {
  const { user } = useAuth();
  const logout = useLogout();
  const lowStock = usePharmacyLowStock();
  const navigate = useNavigate();
  const visible = (path: string) => canAccess(user?.role, rolesForPath(path));

  function handleLogout() {
    logout.mutate(undefined, {
      onSuccess: () => navigate("/login", { replace: true }),
      onError: (error) => toast.error(error.message),
    });
  }

  function renderItem(item: NavItem) {
    const Icon = item.icon;
    return (
      <NavLink
        key={item.to}
        to={item.to}
        end={item.to === "/"}
        className={({ isActive }) =>
          cn(
            "flex items-center gap-3 rounded-md px-3 py-2 text-sm font-medium text-sidebar-foreground transition-colors duration-150 hover:bg-sidebar-accent hover:text-sidebar-accent-foreground focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-sidebar-ring",
            isActive && "bg-sidebar-accent text-sidebar-accent-foreground",
          )
        }
      >
        <Icon className="size-4 shrink-0" aria-hidden="true" />
        <span className="truncate">{item.label}</span>
        {item.to === "/pharmacy" && Boolean(lowStock.data) && (
          <Badge variant="destructive" className="ml-auto px-1.5 py-0">
            {lowStock.data}
          </Badge>
        )}
      </NavLink>
    );
  }

  const settings = SETTINGS_ITEMS.filter((item) => visible(item.to));

  return (
    <aside className="flex h-dvh w-60 shrink-0 flex-col border-r bg-sidebar text-sidebar-foreground">
      <div className="border-b px-5 py-5">
        <p className="text-sm font-semibold leading-tight">Bismi Complex Hospital</p>
        <p className="mt-1 text-xs text-muted-foreground">Daily operations</p>
      </div>

      <div className="border-b p-3">
        <CommandPalette />
      </div>

      <nav className="flex-1 space-y-4 overflow-y-auto p-3" aria-label="Main navigation">
        {NAV_SECTIONS.map((section) => {
          const items = section.items.filter((item) => visible(item.to));
          if (items.length === 0) return null;
          return (
            <div key={section.label} className="space-y-1">
              <p className="px-3 pb-1 text-[10px] font-semibold tracking-[0.14em] text-muted-foreground uppercase">
                {section.label}
              </p>
              {items.map(renderItem)}
            </div>
          );
        })}
        {settings.length > 0 && (
          <div className="space-y-1">
            <p className="px-3 pb-1 text-[10px] font-semibold tracking-[0.14em] text-muted-foreground uppercase">
              Settings
            </p>
            {settings.map(renderItem)}
          </div>
        )}
      </nav>

      <div className="border-t p-2">
        <ConnectionDialog />
        <div className="flex items-center gap-2 px-2 pb-2">
          <div className="min-w-0 flex-1">
            {user && (
              <>
                <p className="truncate text-xs font-medium text-foreground">{user.fullName}</p>
                <p className="text-[11px] capitalize text-muted-foreground">{user.role}</p>
              </>
            )}
          </div>
          <ThemeToggle />
          <Button
            variant="ghost"
            size="icon-sm"
            aria-label="Sign out"
            title="Sign out"
            disabled={logout.isPending}
            onClick={handleLogout}
          >
            <LogOut />
          </Button>
        </div>
      </div>
    </aside>
  );
}
