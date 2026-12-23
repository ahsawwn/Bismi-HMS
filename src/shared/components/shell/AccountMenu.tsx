import { useState } from "react";
import { Download, Globe2, KeyRound, LogOut, Settings } from "lucide-react";
import { useNavigate } from "react-router-dom";
import { toast } from "sonner";

import { useLogout } from "@/features/auth/hooks/useAuth";
import { canAccess, rolesForPath } from "@/features/auth/lib/roles";
import { useAuth } from "@/features/auth/providers/AuthProvider";
import { ConnectionDialog } from "@/features/settings/components/ConnectionDialog";
import { Badge } from "@/shared/components/ui/badge";
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuLabel,
  DropdownMenuSeparator,
  DropdownMenuTrigger,
} from "@/shared/components/ui/dropdown-menu";
import { useInstallPrompt } from "@/shared/hooks/useInstallPrompt";

/** Avatar + role; password, LAN connection, install and sign out. Top bar and phone header. */
export function AccountMenu() {
  const { user } = useAuth();
  const logout = useLogout();
  const navigate = useNavigate();
  const [connectionOpen, setConnectionOpen] = useState(false);
  const { canInstall, install } = useInstallPrompt();

  function handleLogout() {
    logout.mutate(undefined, {
      onSuccess: () => navigate("/login", { replace: true }),
      onError: (error) => toast.error(error.message),
    });
  }

  return (
    <>
      <DropdownMenu>
        <DropdownMenuTrigger asChild>
          <button
            type="button"
            aria-label="Account menu"
            className="flex h-9 items-center gap-2 rounded-full p-0.5 outline-none transition-colors hover:bg-foreground/5 focus-visible:ring-2 focus-visible:ring-ring lg:pr-1.5"
          >
            <span className="flex size-8 items-center justify-center rounded-full bg-primary/15 text-sm font-semibold text-primary">
              {user?.fullName.charAt(0).toUpperCase() ?? "U"}
            </span>
            <Badge variant="secondary" className="hidden lg:inline-flex">{user?.roleLabel}</Badge>
          </button>
        </DropdownMenuTrigger>
        <DropdownMenuContent align="end" className="min-w-56">
          <DropdownMenuLabel>
            <p className="truncate">{user?.fullName ?? "Account"}</p>
            <p className="text-xs font-normal text-muted-foreground">{user?.roleLabel}</p>
          </DropdownMenuLabel>
          <DropdownMenuSeparator />
          <DropdownMenuItem onSelect={() => navigate("/change-password")}>
            <KeyRound className="size-4" /> Change password
          </DropdownMenuItem>
          <DropdownMenuItem onSelect={() => setConnectionOpen(true)}>
            <Globe2 className="size-4" /> LAN connection
          </DropdownMenuItem>
          {canInstall && (
            <DropdownMenuItem onSelect={() => void install()}>
              <Download className="size-4" /> Install app
            </DropdownMenuItem>
          )}
          {canAccess(user?.role, rolesForPath("/settings")) && (
            <DropdownMenuItem onSelect={() => navigate("/settings")}>
              <Settings className="size-4" /> Hospital settings
            </DropdownMenuItem>
          )}
          <DropdownMenuSeparator />
          <DropdownMenuItem disabled={logout.isPending} onSelect={handleLogout}>
            <LogOut className="size-4" /> Sign out
          </DropdownMenuItem>
        </DropdownMenuContent>
      </DropdownMenu>
      <ConnectionDialog open={connectionOpen} onOpenChange={setConnectionOpen} />
    </>
  );
}
