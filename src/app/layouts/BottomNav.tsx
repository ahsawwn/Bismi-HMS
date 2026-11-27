import { NavLink } from "react-router-dom";
import {
  BedDouble,
  ClipboardList,
  FlaskConical,
  ListOrdered,
  Pill,
  Settings,
  Stethoscope,
  Users,
  type LucideIcon,
} from "lucide-react";

import { useAuth } from "@/features/auth/providers/AuthProvider";
import { canAccess, rolesForPath } from "@/features/auth/lib/roles";
import { cn } from "@/shared/lib/utils";

interface NavItem {
  to: string;
  label: string;
  icon: LucideIcon;
}

const items: NavItem[] = [
  { to: "/", label: "Visits", icon: ClipboardList },
  { to: "/queue", label: "Queue", icon: ListOrdered },
  { to: "/doctor/queue", label: "Doctor", icon: Stethoscope },
  { to: "/patients", label: "Patients", icon: Users },
  { to: "/ipd", label: "IPD", icon: BedDouble },
  { to: "/labs", label: "Labs", icon: FlaskConical },
  { to: "/pharmacy", label: "Pharmacy", icon: Pill },
  { to: "/settings", label: "Settings", icon: Settings },
];

/** Compact navigation below md:; the sidebar takes over at md: and up. */
export function BottomNav() {
  const { user } = useAuth();
  const visible = items.filter(({ to }) => canAccess(user?.role, rolesForPath(to)));

  return (
    <nav
      aria-label="Primary navigation"
      className="fixed inset-x-0 bottom-0 z-40 flex h-16 items-stretch border-t bg-card/95 pb-[env(safe-area-inset-bottom)] backdrop-blur md:hidden"
    >
      {visible.map(({ to, label, icon: Icon }) => (
        <NavLink
          key={to}
          to={to}
          end={to === "/"}
          className={({ isActive }) =>
            cn(
              "flex flex-1 flex-col items-center justify-center gap-1 text-[11px] font-medium text-muted-foreground transition-colors duration-150",
              isActive && "text-primary",
            )
          }
        >
          <Icon className="size-5" aria-hidden="true" />
          {label}
        </NavLink>
      ))}
    </nav>
  );
}
