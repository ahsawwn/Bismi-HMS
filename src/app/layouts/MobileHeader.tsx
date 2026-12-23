import { useState } from "react";
import { Link } from "react-router-dom";
import { Menu } from "lucide-react";

import { DutyStatusButton } from "@/features/attendance/components/DutyStatusButton";
import { roleLabel } from "@/features/auth/lib/roles";
import { useAuth } from "@/features/auth/providers/AuthProvider";
import { NotificationBell } from "@/features/notifications/components/NotificationBell";
import { AccountMenu } from "@/shared/components/shell/AccountMenu";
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
  const [menuOpen, setMenuOpen] = useState(false);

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
      <Link to="/home" aria-label="Home" className="min-w-0 flex-1">
        <p className="truncate text-sm font-semibold">Bismi Complex</p>
        <p className="truncate text-[11px] text-muted-foreground">
          {user ? `${user.fullName} · ${roleLabel(user.role)}` : "Hospital"}
        </p>
      </Link>
      <DutyStatusButton className="max-w-[11rem]" />
      <NotificationBell />
      <ThemeToggle />
      <AccountMenu />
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
