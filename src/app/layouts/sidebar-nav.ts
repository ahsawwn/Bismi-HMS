import {
  Banknote,
  BarChart3,
  BedDouble,
  BookOpen,
  Building2,
  ClipboardList,
  FileText,
  FlaskConical,
  Gauge,
  LayoutDashboard,
  ListOrdered,
  Pill,
  Printer,
  Receipt,
  Stethoscope,
  UserRound,
  Users,
  UsersRound,
  Wallet,
  type LucideIcon,
} from "lucide-react";

import type { Role } from "@/features/auth/schemas/authSchema";
import { canAccess, rolesForPath } from "@/features/auth/lib/roles";

export interface NavItem {
  to: string;
  label: string;
  shortLabel: string;
  icon: LucideIcon;
  /** Narrows the group's roles, e.g. to avoid showing an item twice for admin. */
  roles?: readonly Role[];
}

export interface NavGroup {
  label: string;
  roles: readonly Role[];
  items: NavItem[];
}

/**
 * Single source for the sidebar, mobile sheet and bottom bar. Group roles decide
 * which sections a role sees; `rolesForPath` still gates every item, so nothing
 * here can widen access. Doctors see only Clinical; lab users only Lab.
 */
export const NAV_GROUPS: readonly NavGroup[] = [
  {
    label: "Front Desk",
    roles: ["admin", "reception"],
    items: [
      { to: "/queue", label: "Queue", shortLabel: "Queue", icon: ListOrdered },
      { to: "/", label: "Visits", shortLabel: "Visits", icon: ClipboardList },
      { to: "/patients", label: "Patients", shortLabel: "Patients", icon: Users },
      { to: "/print-inbox", label: "Print inbox", shortLabel: "Print", icon: Printer },
    ],
  },
  {
    label: "Clinical",
    roles: ["admin", "reception", "doctor"],
    items: [
      { to: "/doctor/queue", label: "Doctor desk", shortLabel: "Desk", icon: Stethoscope },
      { to: "/", label: "Visits", shortLabel: "Visits", icon: ClipboardList, roles: ["doctor"] },
      { to: "/patients", label: "Patients", shortLabel: "Patients", icon: Users, roles: ["doctor"] },
      { to: "/ipd", label: "Inpatient", shortLabel: "IPD", icon: BedDouble },
      { to: "/labs", label: "Labs", shortLabel: "Labs", icon: FlaskConical, roles: ["doctor"] },
    ],
  },
  {
    label: "Lab",
    roles: ["admin", "reception", "lab"],
    items: [
      { to: "/labs", label: "Lab orders", shortLabel: "Labs", icon: FlaskConical },
      {
        to: "/lab/print-approvals",
        label: "Print approvals",
        shortLabel: "Approvals",
        icon: Printer,
        roles: ["admin", "lab"],
      },
    ],
  },
  {
    label: "Pharmacy",
    roles: ["admin", "pharmacy"],
    items: [{ to: "/pharmacy", label: "Pharmacy", shortLabel: "Pharmacy", icon: Pill }],
  },
  {
    label: "Finance",
    roles: ["admin", "reception", "accountant"],
    items: [
      { to: "/dashboard", label: "Dashboard", shortLabel: "Home", icon: LayoutDashboard },
      { to: "/invoices", label: "Invoices", shortLabel: "Bills", icon: FileText },
      { to: "/income", label: "Income", shortLabel: "Income", icon: Wallet },
      { to: "/expenses", label: "Expenses", shortLabel: "Expenses", icon: Receipt },
      { to: "/payroll", label: "Payroll", shortLabel: "Payroll", icon: Banknote, roles: ["admin"] },
      { to: "/daily-records", label: "Daily records", shortLabel: "Records", icon: BookOpen },
      { to: "/reports", label: "Reports", shortLabel: "Reports", icon: BarChart3, roles: ["admin"] },
    ],
  },
  {
    label: "Settings",
    roles: ["admin"],
    items: [
      { to: "/owner", label: "Owner ops", shortLabel: "Ops", icon: Gauge },
      { to: "/settings", label: "Hospital", shortLabel: "Hospital", icon: Building2 },
      { to: "/settings/doctors", label: "Doctors", shortLabel: "Doctors", icon: Stethoscope },
      { to: "/settings/staff", label: "Staff", shortLabel: "Staff", icon: UsersRound },
      { to: "/settings/users", label: "Users", shortLabel: "Users", icon: UserRound },
    ],
  },
];

/** Groups (and items inside them) visible to `role`; empty groups are dropped. */
export function navGroupsForRole(role: Role | undefined): NavGroup[] {
  if (!role) return [];
  return NAV_GROUPS.filter((group) => group.roles.includes(role))
    .map((group) => ({
      ...group,
      items: group.items.filter(
        (item) => (!item.roles || item.roles.includes(role)) && canAccess(role, rolesForPath(item.to)),
      ),
    }))
    .filter((group) => group.items.length > 0);
}

/** Flat, de-duplicated item list for compact navigation. */
export function navItemsForRole(role: Role | undefined): NavItem[] {
  const seen = new Set<string>();
  return navGroupsForRole(role)
    .flatMap((group) => group.items)
    .filter((item) => !seen.has(item.to) && Boolean(seen.add(item.to)));
}
