import { NavLink } from "react-router-dom";
import {
  BarChart3,
  FolderOpen,
  LayoutDashboard,
  Receipt,
  Settings,
  Stethoscope,
  Wallet,
  type LucideIcon,
} from "lucide-react";

import { cn } from "@/shared/lib/utils";

interface NavItem {
  to: string;
  label: string;
  icon: LucideIcon;
}

const navigation: NavItem[] = [
  { to: "/dashboard", label: "Dashboard", icon: LayoutDashboard },
  { to: "/income", label: "Income", icon: Wallet },
  { to: "/expenses", label: "Expenses", icon: Receipt },
  { to: "/records", label: "Records", icon: FolderOpen },
  { to: "/reports", label: "Reports", icon: BarChart3 },
];

export function Sidebar() {
  return (
    <aside className="flex h-screen w-60 shrink-0 flex-col border-r bg-sidebar text-sidebar-foreground">
      <div className="border-b px-6 py-5">
        <p className="text-sm font-semibold leading-tight">
          Bismi Complex Hospital
        </p>
        <p className="mt-1 text-xs text-muted-foreground">Daily operations</p>
      </div>

      <nav className="flex-1 space-y-1 p-3" aria-label="Main navigation">
        {navigation.map(({ to, label, icon: Icon }) => (
          <NavLink
            key={to}
            to={to}
            className={({ isActive }) =>
              cn(
                "flex items-center gap-3 rounded-md px-3 py-2 text-sm font-medium text-sidebar-foreground transition-colors hover:bg-sidebar-accent hover:text-sidebar-accent-foreground focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-sidebar-ring",
                isActive && "bg-sidebar-accent text-sidebar-accent-foreground",
              )
            }
          >
            <Icon className="size-4" aria-hidden="true" />
            {label}
          </NavLink>
        ))}
      </nav>

      <div className="border-t p-3">
        <p className="px-3 pb-2 text-xs font-semibold text-muted-foreground">Settings</p>
        <NavLink
          to="/settings/doctors"
          className={({ isActive }) =>
            cn(
              "flex items-center gap-3 rounded-md px-3 py-2 text-sm font-medium transition-colors hover:bg-sidebar-accent hover:text-sidebar-accent-foreground focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-sidebar-ring",
              isActive && "bg-sidebar-accent text-sidebar-accent-foreground",
            )
          }
        >
          <Stethoscope className="size-4" aria-hidden="true" />
          Doctors
        </NavLink>
      </div>
      <div className="border-t px-6 py-4 text-xs text-muted-foreground">
        <Settings className="mr-1 inline size-3" aria-hidden="true" />
        Single-user desktop edition
      </div>
    </aside>
  );
}
