import { useState } from "react";
import { NavLink, useNavigate } from "react-router-dom";
import { MoreHorizontal, type LucideIcon } from "lucide-react";

import { useAuth } from "@/features/auth/providers/AuthProvider";
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuLabel,
  DropdownMenuSeparator,
  DropdownMenuTrigger,
} from "@/shared/components/ui/dropdown-menu";
import { cn } from "@/shared/lib/utils";
import { navItemsForRole, type NavItem } from "./sidebar-nav";

function NavButton({
  item,
  icon: Icon,
  label,
}: {
  item: NavItem;
  icon: LucideIcon;
  label: string;
}) {
  return (
    <NavLink
      to={item.to}
      end={item.to === "/"}
      className={({ isActive }) =>
        cn(
          "flex min-w-14 flex-1 flex-col items-center justify-center gap-0.5 px-1 text-[11px] font-medium text-muted-foreground transition-colors duration-150",
          isActive && "text-primary",
        )
      }
    >
      <Icon className="size-5 shrink-0" aria-hidden="true" />
      <span className="max-w-full truncate">{label}</span>
    </NavLink>
  );
}

/** Roles that get the bottom tab bar below md:; everyone else uses the top-bar Sheet. */
export const BOTTOM_NAV_ROLES = ["doctor", "lab"] as const;

export function hasBottomNav(role: string | undefined) {
  return !!role && (BOTTOM_NAV_ROLES as readonly string[]).includes(role);
}

/** Thumb-reach tabs for doctor/lab phones; hidden at md: and up. */
export function BottomNav() {
  const { user } = useAuth();
  const navigate = useNavigate();
  const [moreOpen, setMoreOpen] = useState(false);
  if (!hasBottomNav(user?.role)) return null;
  const items = navItemsForRole(user?.role);
  const primary = items.slice(0, 4).map((item) => ({ item, icon: item.icon, label: item.shortLabel }));
  const overflow = items.slice(4);

  return (
    <nav
      aria-label="Primary navigation"
      className="fixed inset-x-0 bottom-0 z-40 flex h-14 box-content items-stretch border-t bg-card/95 pb-[env(safe-area-inset-bottom)] backdrop-blur md:hidden"
    >
      {primary.map(({ item, icon, label }) => (
        <NavButton key={item.to} item={item} icon={icon} label={label} />
      ))}
      {overflow.length > 0 && (
        <DropdownMenu open={moreOpen} onOpenChange={setMoreOpen}>
          <DropdownMenuTrigger asChild>
            <button
              type="button"
              aria-label="More pages"
              className="flex min-w-14 flex-1 flex-col items-center justify-center gap-0.5 px-1 text-[11px] font-medium text-muted-foreground transition-colors duration-150 data-[state=open]:text-primary"
            >
              <MoreHorizontal className="size-5" aria-hidden="true" />
              More
            </button>
          </DropdownMenuTrigger>
          <DropdownMenuContent align="end" side="top" className="max-h-[60vh] min-w-48 overflow-y-auto">
            <DropdownMenuLabel>All pages</DropdownMenuLabel>
            <DropdownMenuSeparator />
            {overflow.map((item) => {
              const Icon = item.icon;
              return (
                <DropdownMenuItem
                  key={item.to}
                  onSelect={() => {
                    setMoreOpen(false);
                    navigate(item.to);
                  }}
                >
                  <Icon className="size-4" aria-hidden="true" />
                  {item.label}
                </DropdownMenuItem>
              );
            })}
          </DropdownMenuContent>
        </DropdownMenu>
      )}
    </nav>
  );
}
