import {
  Banknote,
  BarChart3,
  Coins,
  BedDouble,
  BookOpen,
  Building2,
  CalendarClock,
  CalendarDays,
  Clock4,
  Droplet,
  Scissors,
  ClipboardList,
  FlaskConical,
  Gauge,
  HandCoins,
  ListChecks,
  Layers3,
  MessagesSquare,
  LayoutDashboard,
  ListOrdered,
  Moon,
  Pill,
  Printer,
  Receipt,
  Siren,
  Stethoscope,
  UserCheck,
  UserRound,
  Users,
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
  /** Placeholder for a later session; rendered as a disabled row, never a link. */
  comingSoon?: boolean;
  /** Detail routes that keep this row selected without highlighting its siblings. */
  detailPaths?: readonly string[];
}

export interface NavGroup {
  label: string;
  icon: LucideIcon;
  roles: readonly Role[];
  items: NavItem[];
}

/**
 * Phone navigation: the menu sheet and bottom bar (desktop uses shell/appRegistry.ts). Group roles decide
 * which sections a role sees; `rolesForPath` still gates every real route, so
 * nothing here can widen access.
 */
export const NAV_GROUPS: readonly NavGroup[] = [
  {
    label: "Today",
    icon: Gauge,
    roles: ["admin", "reception"],
    items: [
      { to: "/queue", label: "Today", shortLabel: "Today", icon: Gauge },
      { to: "/attendance", label: "Attendance", shortLabel: "Staff", icon: UserCheck },
      { to: "/roster", label: "Duty Roster", shortLabel: "Roster", icon: CalendarDays },
    ],
  },
  {
    // `/my-roster` is open to every role; the sidebar shows it to staff roles.
    label: "My Work",
    icon: CalendarClock,
    roles: ["reception", "doctor", "lab", "pharmacy"],
    items: [{ to: "/my-roster", label: "My Roster", shortLabel: "Shifts", icon: CalendarClock }],
  },
  {
    label: "Patients",
    icon: Users,
    roles: ["admin", "reception", "doctor"],
    items: [
      {
        to: "/patients",
        label: "Patients",
        shortLabel: "Patients",
        icon: Users,
        detailPaths: ["/patients"],
      },
    ],
  },
  {
    label: "Visits & Tokens",
    icon: ListOrdered,
    roles: ["admin", "reception", "doctor"],
    items: [
      {
        to: "/visits",
        label: "Visits",
        shortLabel: "Visits",
        icon: ClipboardList,
        detailPaths: ["/visits"],
      },
      { to: "/queue", label: "Token Queue", shortLabel: "Queue", icon: ListOrdered, roles: ["admin", "reception"] },
      { to: "/print-inbox", label: "Ready to Print", shortLabel: "Print", icon: Printer, roles: ["admin", "reception"] },
    ],
  },
  {
    label: "Clinical",
    icon: Stethoscope,
    roles: ["admin", "reception", "doctor"],
    items: [
      { to: "/doctor/queue", label: "Doctor Queue", shortLabel: "Desk", icon: Stethoscope, roles: ["admin", "doctor"] },
      { to: "/ipd", label: "IV Board", shortLabel: "IV", icon: BedDouble, roles: ["admin", "reception", "doctor"] },
    ],
  },
  {
    label: "Lab",
    icon: FlaskConical,
    roles: ["admin", "reception", "doctor", "lab"],
    items: [
      { to: "/labs", label: "Lab Queue", shortLabel: "Labs", icon: FlaskConical },
      {
        to: "/labs/order",
        label: "Order Lab Tests",
        shortLabel: "Order",
        icon: ClipboardList,
        roles: ["admin", "reception"],
      },
      {
        to: "/labs/intake",
        label: "New Lab Patient",
        shortLabel: "Intake",
        icon: UserRound,
        roles: ["admin", "lab"],
      },
      {
        to: "/labs/tests",
        label: "Test Catalog",
        shortLabel: "Tests",
        icon: FlaskConical,
        roles: ["admin", "lab"],
      },
      {
        to: "/labs/profiles",
        label: "Test Profiles",
        shortLabel: "Profiles",
        icon: Layers3,
        roles: ["admin", "lab"],
      },
      {
        to: "/labs/dispatches",
        label: "External Lab",
        shortLabel: "External",
        icon: FlaskConical,
        roles: ["admin", "reception", "lab"],
      },
      {
        to: "/lab/print-approvals",
        label: "Print Approvals",
        shortLabel: "Approvals",
        icon: Printer,
        roles: ["admin", "lab"],
      },
    ],
  },
  {
    label: "Tasks",
    icon: ListChecks,
    roles: ["admin", "reception", "doctor"],
    items: [{ to: "/tasks", label: "Tasks", shortLabel: "Tasks", icon: ListChecks }],
  },
  {
    label: "Chat",
    icon: MessagesSquare,
    roles: ["admin", "reception", "doctor", "lab", "pharmacy", "accountant"],
    items: [{ to: "/chat", label: "Chat", shortLabel: "Chat", icon: MessagesSquare }],
  },
  {
    label: "Surgery / OT",
    icon: Scissors,
    roles: ["admin", "reception", "doctor"],
    items: [
      { to: "/ot", label: "Surgery / OT", shortLabel: "OT", icon: Scissors, detailPaths: ["/ot"] },
    ],
  },
  {
    label: "Blood Bank",
    icon: Droplet,
    roles: ["admin", "reception", "lab"],
    items: [
      {
        to: "/blood-bank",
        label: "Blood Bank",
        shortLabel: "Blood",
        icon: Droplet,
        detailPaths: ["/blood-bank"],
      },
    ],
  },
  {
    label: "Pharmacy",
    icon: Pill,
    // Reception sees the trolley and the night pharmacy: `rolesForPath` hides the other rows.
    roles: ["admin", "reception", "pharmacy"],
    items: [
      { to: "/pharmacy", label: "Main Pharmacy", shortLabel: "Pharmacy", icon: Pill },
      {
        to: "/pharmacy/trolley",
        label: "Emergency Trolley",
        shortLabel: "Trolley",
        icon: Siren,
        detailPaths: ["/pharmacy/trolley"],
      },
      {
        to: "/pharmacy/night",
        label: "Night Pharmacy",
        shortLabel: "Night",
        icon: Moon,
        detailPaths: ["/pharmacy/night"],
      },
    ],
  },
  {
    label: "Finance",
    icon: Wallet,
    roles: ["admin", "reception", "accountant"],
    items: [
      {
        to: "/daily-records",
        label: "Daily Records",
        shortLabel: "Records",
        icon: BookOpen,
        detailPaths: ["/daily-records"],
      },
      { to: "/payments", label: "Payments", shortLabel: "Payments", icon: HandCoins },
      { to: "/expenses", label: "Expenses", shortLabel: "Expenses", icon: Receipt },
      { to: "/income", label: "Income", shortLabel: "Income", icon: Wallet },
      { to: "/payroll", label: "Payroll", shortLabel: "Payroll", icon: Banknote, roles: ["admin"] },
      { to: "/reports", label: "Reports", shortLabel: "Reports", icon: BarChart3, roles: ["admin"] },
      { to: "/earnings", label: "Earnings", shortLabel: "Earnings", icon: Coins, roles: ["admin"] },
    ],
  },
  {
    label: "Admin",
    icon: Building2,
    roles: ["admin"],
    items: [
      { to: "/owner", label: "Owner Dashboard", shortLabel: "Owner", icon: LayoutDashboard },
      { to: "/shifts", label: "Shifts", shortLabel: "Shifts", icon: Clock4 },
      {
        to: "/settings",
        label: "Settings",
        shortLabel: "Settings",
        icon: UserRound,
        detailPaths: ["/settings"],
      },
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

/** Flat, de-duplicated list for compact navigation; placeholders are excluded. */
export function navItemsForRole(role: Role | undefined): NavItem[] {
  const seen = new Set<string>();
  return navGroupsForRole(role)
    .flatMap((group) => group.items)
    .filter((item) => !item.comingSoon)
    .filter((item) => !seen.has(item.to) && Boolean(seen.add(item.to)));
}
