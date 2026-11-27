import { useState } from "react";
import { useNavigate } from "react-router-dom";
import { Globe2, KeyRound, LogOut, Settings } from "lucide-react";
import { toast } from "sonner";

import { useLogout } from "@/features/auth/hooks/useAuth";
import { canAccess, roleLabel, rolesForPath } from "@/features/auth/lib/roles";
import { useAuth } from "@/features/auth/providers/AuthProvider";
import { ConnectionDialog } from "@/features/settings/components/ConnectionDialog";
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuLabel,
  DropdownMenuSeparator,
  DropdownMenuTrigger,
} from "@/shared/components/ui/dropdown-menu";
import { ThemeToggle } from "@/shared/components/ui/theme-toggle";

/** Compact top bar for phones; the sidebar replaces it at md:. */
export function MobileHeader() {
  const { user } = useAuth();
  const logout = useLogout();
  const navigate = useNavigate();
  const [connectionOpen, setConnectionOpen] = useState(false);

  return (
    <header className="mb-4 flex items-center gap-2 border-b pb-3 md:hidden">
      <div className="min-w-0 flex-1">
        <p className="truncate text-sm font-semibold">Bismi Complex</p>
        <p className="truncate text-[11px] text-muted-foreground">
          {user ? `${user.fullName} · ${roleLabel(user.role)}` : "Hospital"}
        </p>
      </div>
      <ThemeToggle />
      <DropdownMenu>
        <DropdownMenuTrigger asChild>
          <button
            type="button"
            aria-label="Account menu"
            className="flex size-8 items-center justify-center rounded-md border text-sm font-medium transition-colors duration-150 hover:bg-accent"
          >
            {user?.fullName?.charAt(0).toUpperCase() ?? "U"}
          </button>
        </DropdownMenuTrigger>
        <DropdownMenuContent align="end" className="min-w-48">
          <DropdownMenuLabel>Account</DropdownMenuLabel>
          <DropdownMenuSeparator />
          <DropdownMenuItem onSelect={() => navigate("/change-password")}>
            <KeyRound className="size-4" /> Change password
          </DropdownMenuItem>
          <DropdownMenuItem onSelect={() => setConnectionOpen(true)}>
            <Globe2 className="size-4" /> LAN connection
          </DropdownMenuItem>
          {canAccess(user?.role, rolesForPath("/settings")) && (
            <DropdownMenuItem onSelect={() => navigate("/settings")}>
              <Settings className="size-4" /> Hospital settings
            </DropdownMenuItem>
          )}
          <DropdownMenuSeparator />
          <DropdownMenuItem
            onSelect={() =>
              logout.mutate(undefined, {
                onSuccess: () => navigate("/login", { replace: true }),
                onError: (error) => toast.error(error.message),
              })
            }
          >
            <LogOut className="size-4" /> Sign out
          </DropdownMenuItem>
        </DropdownMenuContent>
      </DropdownMenu>
      <ConnectionDialog open={connectionOpen} onOpenChange={setConnectionOpen} />
    </header>
  );
}
