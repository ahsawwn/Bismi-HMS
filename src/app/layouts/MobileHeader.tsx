import { useState } from "react";
import { useNavigate } from "react-router-dom";
import { Download, Globe2, KeyRound, LogOut, Menu, Settings } from "lucide-react";
import { toast } from "sonner";

import { DutyStatusButton } from "@/features/attendance/components/DutyStatusButton";
import { useLogout } from "@/features/auth/hooks/useAuth";
import { useInstallPrompt } from "@/shared/hooks/useInstallPrompt";
import { canAccess, roleLabel, rolesForPath } from "@/features/auth/lib/roles";
import { useAuth } from "@/features/auth/providers/AuthProvider";
import { NotificationBell } from "@/features/notifications/components/NotificationBell";
import { ConnectionDialog } from "@/features/settings/components/ConnectionDialog";
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuLabel,
  DropdownMenuSeparator,
  DropdownMenuTrigger,
} from "@/shared/components/ui/dropdown-menu";
import {
  Sheet,
  SheetContent,
  SheetDescription,
  SheetHeader,
  SheetTitle,
} from "@/shared/components/ui/sheet";
import { ThemeToggle } from "@/shared/components/ui/theme-toggle";
import { SidebarNav } from "./SidebarNav";

/** h-14 top bar for phones: menu opens the sidebar nav in a Sheet. Hidden at md:. */
export function MobileHeader() {
  const { user } = useAuth();
  const logout = useLogout();
  const navigate = useNavigate();
  const [connectionOpen, setConnectionOpen] = useState(false);
  const [menuOpen, setMenuOpen] = useState(false);
  const { canInstall, install } = useInstallPrompt();

  return (
    <header className="sticky top-0 z-30 flex h-14 items-center gap-2 border-b bg-card/95 px-3 backdrop-blur md:hidden">
      <button
        type="button"
        aria-label="Open navigation"
        onClick={() => setMenuOpen(true)}
        className="flex size-9 items-center justify-center rounded-md transition-colors duration-150 hover:bg-accent focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none"
      >
        <Menu className="size-5" aria-hidden="true" />
      </button>
      <div className="min-w-0 flex-1">
        <p className="truncate text-sm font-semibold">Bismi Complex</p>
        <p className="truncate text-[11px] text-muted-foreground">
          {user ? `${user.fullName} · ${roleLabel(user.role)}` : "Hospital"}
        </p>
      </div>
      <DutyStatusButton className="max-w-[11rem]" />
      <NotificationBell />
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
      <Sheet open={menuOpen} onOpenChange={setMenuOpen}>
        <SheetContent side="left" className="gap-0 p-0">
          <SheetHeader className="h-14 justify-center border-b py-0">
            <SheetTitle className="text-sm">Bismi Complex</SheetTitle>
            <SheetDescription className="sr-only">Main navigation</SheetDescription>
          </SheetHeader>
          <SidebarNav onNavigate={() => setMenuOpen(false)} className="sidebar-scroll flex-1 overflow-y-auto p-3" />
        </SheetContent>
      </Sheet>
    </header>
  );
}
