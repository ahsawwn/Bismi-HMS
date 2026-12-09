import { useState } from "react";
import { useNavigate } from "react-router-dom";
import { ChevronLeft, ChevronRight, Globe2, KeyRound, LogOut } from "lucide-react";
import { toast } from "sonner";

import { useLogout } from "@/features/auth/hooks/useAuth";
import { useAuth } from "@/features/auth/providers/AuthProvider";
import { ConnectionDialog } from "@/features/settings/components/ConnectionDialog";
import { CommandPalette } from "@/features/search/components/CommandPalette";
import { Button } from "@/shared/components/ui/button";
import { NotificationBell } from "@/features/notifications/components/NotificationBell";
import { ThemeToggle } from "@/shared/components/ui/theme-toggle";
import { cn } from "@/shared/lib/utils";
import { SidebarNav } from "./SidebarNav";
import { SidebarNavCollapsed } from "./SidebarNavCollapsed";
import { useSidebarCollapsed } from "./useSidebarCollapsed";

export function Sidebar() {
  const { user } = useAuth();
  const logout = useLogout();
  const navigate = useNavigate();
  const { collapsed, toggle } = useSidebarCollapsed();
  const [connectionOpen, setConnectionOpen] = useState(false);
  const toggleLabel = collapsed ? "Expand sidebar (Ctrl+B)" : "Collapse sidebar (Ctrl+B)";

  function handleLogout() {
    logout.mutate(undefined, {
      onSuccess: () => navigate("/login", { replace: true }),
      onError: (error) => toast.error(error.message),
    });
  }

  return (
    <aside
      className={cn(
        "flex h-dvh shrink-0 flex-col overflow-hidden border-r bg-sidebar text-sidebar-foreground transition-[width] duration-200 ease-out",
        collapsed ? "w-16" : "w-60",
      )}
    >
      <div className={cn("flex items-center gap-2 border-b py-5", collapsed ? "justify-center px-2" : "px-5 pr-3")}>
        {!collapsed && (
          <div className="min-w-0 flex-1">
            <p className="truncate text-sm font-semibold leading-tight">Bismi Complex Hospital</p>
            <p className="mt-1 truncate text-xs text-muted-foreground">Daily operations</p>
          </div>
        )}
        <Button
          variant="ghost"
          size="icon-sm"
          aria-label={toggleLabel}
          title={toggleLabel}
          aria-expanded={!collapsed}
          onClick={toggle}
          className="hidden shrink-0 lg:inline-flex"
        >
          {collapsed ? <ChevronRight /> : <ChevronLeft />}
        </Button>
      </div>

      {collapsed ? <SidebarNavCollapsed /> : <SidebarNav />}

      <div className="border-t p-2">
        <div className="px-1 pb-1">
          <CommandPalette compact={collapsed} />
        </div>
        {collapsed ? (
          <>
            <Button
              variant="ghost"
              size="sm"
              className="w-full"
              aria-label="LAN connection"
              title="LAN connection"
              onClick={() => setConnectionOpen(true)}
            >
              <Globe2 className="size-4" />
            </Button>
            <ConnectionDialog open={connectionOpen} onOpenChange={setConnectionOpen} />
          </>
        ) : (
          <ConnectionDialog />
        )}
        <div className={cn("flex items-center gap-2 px-2 pb-2", collapsed && "flex-col px-0 pt-1")}>
          {!collapsed && (
            <div className="min-w-0 flex-1">
              {user && (
                <>
                  <p className="truncate text-xs font-medium text-foreground">{user.fullName}</p>
                  <p className="text-[11px] capitalize text-muted-foreground">{user.role}</p>
                </>
              )}
            </div>
          )}
          <NotificationBell />
          <ThemeToggle />
          <Button
            variant="ghost"
            size="icon-sm"
            aria-label="Change password"
            title="Change password"
            onClick={() => navigate("/change-password")}
          >
            <KeyRound />
          </Button>
          <Button
            variant="ghost"
            size="icon-sm"
            aria-label="Sign out"
            title={user ? `Sign out ${user.fullName}` : "Sign out"}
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
