import { NavLink, useNavigate } from "react-router-dom";
import {
  Banknote,
  BarChart3,
  BedDouble,
  BookOpen,
  Building2,
  ClipboardList,
  FlaskConical,
  LayoutDashboard,
  ListOrdered,
  LogOut,
  Pill,
  Receipt,
  FileText,
  Settings,
  Stethoscope,
  UserRound,
  Users,
  UsersRound,
  Wallet,
  type LucideIcon,
} from "lucide-react";
import { toast } from "sonner";

import { useLogout } from "@/features/auth/hooks/useAuth";
import { canAccess, rolesForPath } from "@/features/auth/lib/roles";
import { useAuth } from "@/features/auth/providers/AuthProvider";
import { usePharmacyLowStock } from "@/features/pharmacy/hooks/usePharmacy";
import { CommandPalette } from "@/features/search/components/CommandPalette";
import { Badge } from "@/shared/components/ui/badge";
import { Button } from "@/shared/components/ui/button";
import { cn } from "@/shared/lib/utils";

interface NavItem {
  to: string;
  label: string;
  icon: LucideIcon;
}

const navigation: NavItem[] = [
  { to: "/", label: "Visits", icon: ClipboardList },
  { to: "/queue", label: "Queue", icon: ListOrdered },
  { to: "/doctor/queue", label: "Doctor queue", icon: Stethoscope },
  { to: "/patients", label: "Patients", icon: Users },
  { to: "/ipd", label: "Inpatient", icon: BedDouble },
  { to: "/labs", label: "Labs", icon: FlaskConical },
  { to: "/pharmacy", label: "Pharmacy", icon: Pill },
  { to: "/invoices", label: "Invoices", icon: FileText },
  { to: "/daily-records", label: "Daily Records", icon: BookOpen },
  { to: "/reports", label: "Reports", icon: BarChart3 },
  { to: "/dashboard", label: "Dashboard", icon: LayoutDashboard },
  { to: "/income", label: "Income", icon: Wallet },
  { to: "/expenses", label: "Expenses", icon: Receipt },
  { to: "/payroll", label: "Payroll", icon: Banknote },
];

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

  return (
    <aside className="flex h-screen w-60 shrink-0 flex-col border-r bg-sidebar text-sidebar-foreground">
      <div className="border-b px-6 py-5">
        <p className="text-sm font-semibold leading-tight">
          Bismi Complex Hospital
        </p>
        <p className="mt-1 text-xs text-muted-foreground">Daily operations</p>
      </div>

      <div className="border-b p-3">
        <CommandPalette />
      </div>

      <nav className="flex-1 space-y-1 p-3" aria-label="Main navigation">
        {navigation
          .filter(({ to }) => visible(to))
          .map(({ to, label, icon: Icon }) => (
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
              {to === "/pharmacy" && Boolean(lowStock.data) && (
                <Badge variant="destructive" className="ml-auto px-1.5 py-0">
                  {lowStock.data}
                </Badge>
              )}
            </NavLink>
          ))}
      </nav>

      <div className="border-t p-3">
        <p className="px-3 pb-2 text-xs font-semibold text-muted-foreground">Settings</p>
        {visible("/settings/doctors") && (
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
        )}
        {visible("/settings/staff") && (
          <NavLink
            to="/settings/staff"
            className={({ isActive }) =>
              cn(
                "flex items-center gap-3 rounded-md px-3 py-2 text-sm font-medium transition-colors hover:bg-sidebar-accent hover:text-sidebar-accent-foreground focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-sidebar-ring",
                isActive && "bg-sidebar-accent text-sidebar-accent-foreground",
              )
            }
          >
            <UsersRound className="size-4" aria-hidden="true" />
            Staff
          </NavLink>
        )}
        {visible("/settings") && (
          <NavLink
            to="/settings"
            className={({ isActive }) =>
              cn(
                "flex items-center gap-3 rounded-md px-3 py-2 text-sm font-medium transition-colors hover:bg-sidebar-accent hover:text-sidebar-accent-foreground focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-sidebar-ring",
                isActive && "bg-sidebar-accent text-sidebar-accent-foreground",
              )
            }
          >
            <Building2 className="size-4" aria-hidden="true" />
            Hospital
          </NavLink>
        )}
        {visible("/settings/users") && (
          <NavLink
            to="/settings/users"
            className={({ isActive }) =>
              cn(
                "flex items-center gap-3 rounded-md px-3 py-2 text-sm font-medium transition-colors hover:bg-sidebar-accent hover:text-sidebar-accent-foreground focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-sidebar-ring",
                isActive && "bg-sidebar-accent text-sidebar-accent-foreground",
              )
            }
          >
            <UserRound className="size-4" aria-hidden="true" />
            Users
          </NavLink>
        )}
      </div>
      <div className="border-t px-4 py-4 text-xs">
        {user && (
          <div className="mb-3 flex items-center justify-between gap-2">
            <div className="min-w-0">
              <p className="truncate font-medium text-foreground">{user.fullName}</p>
              <p className="capitalize text-muted-foreground">{user.role}</p>
            </div>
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
        )}
        <p className="text-muted-foreground">
          <Settings className="mr-1 inline size-3" aria-hidden="true" />
          Local desktop edition
        </p>
      </div>
    </aside>
  );
}
