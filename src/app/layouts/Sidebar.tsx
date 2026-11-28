import { useNavigate } from "react-router-dom";
import { LogOut } from "lucide-react";
import { toast } from "sonner";

import { useLogout } from "@/features/auth/hooks/useAuth";
import { useAuth } from "@/features/auth/providers/AuthProvider";
import { ConnectionDialog } from "@/features/settings/components/ConnectionDialog";
import { CommandPalette } from "@/features/search/components/CommandPalette";
import { Button } from "@/shared/components/ui/button";
import { ThemeToggle } from "@/shared/components/ui/theme-toggle";
import { SidebarNav } from "./SidebarNav";

export function Sidebar() {
  const { user } = useAuth();
  const logout = useLogout();
  const navigate = useNavigate();

  function handleLogout() {
    logout.mutate(undefined, {
      onSuccess: () => navigate("/login", { replace: true }),
      onError: (error) => toast.error(error.message),
    });
  }

  return (
    <aside className="flex h-dvh w-60 shrink-0 flex-col border-r bg-sidebar text-sidebar-foreground">
      <div className="border-b px-5 py-5">
        <p className="text-sm font-semibold leading-tight">Bismi Complex Hospital</p>
        <p className="mt-1 text-xs text-muted-foreground">Daily operations</p>
      </div>

      <SidebarNav />

      <div className="border-t p-2">
        <div className="px-1 pb-1">
          <CommandPalette />
        </div>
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
