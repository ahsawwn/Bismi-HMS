import {
  Banknote,
  BarChart3,
  BedDouble,
  BookOpen,
  Building2,
  ClipboardList,
  FileText,
  FlaskConical,
  LayoutDashboard,
  ListOrdered,
  Pill,
  Receipt,
  Stethoscope,
  UserRound,
  Users,
  UsersRound,
  Wallet,
  type LucideIcon,
} from "lucide-react";

export interface NavItem {
  to: string;
  label: string;
  shortLabel: string;
  icon: LucideIcon;
}

export interface NavSection {
  label: string;
  items: NavItem[];
}

/**
 * One ordered source of truth for the sidebar, bottom bar and command palette.
 * The order follows the working day: overview → desk → clinical → finance.
 */
export const NAV_SECTIONS: readonly NavSection[] = [
  {
    label: "Overview",
    items: [
      { to: "/dashboard", label: "Dashboard", shortLabel: "Home", icon: LayoutDashboard },
    ],
  },
  {
    label: "Front desk",
    items: [
      { to: "/queue", label: "Queue", shortLabel: "Queue", icon: ListOrdered },
      { to: "/", label: "Visits", shortLabel: "Visits", icon: ClipboardList },
      { to: "/patients", label: "Patients", shortLabel: "Patients", icon: Users },
    ],
  },
  {
    label: "Clinical",
    items: [
      { to: "/doctor/queue", label: "Doctor desk", shortLabel: "Doctor", icon: Stethoscope },
      { to: "/ipd", label: "Inpatient", shortLabel: "IPD", icon: BedDouble },
      { to: "/labs", label: "Labs", shortLabel: "Labs", icon: FlaskConical },
      { to: "/pharmacy", label: "Pharmacy", shortLabel: "Pharmacy", icon: Pill },
    ],
  },
  {
    label: "Finance & records",
    items: [
      { to: "/invoices", label: "Invoices", shortLabel: "Bills", icon: FileText },
      { to: "/income", label: "Income", shortLabel: "Income", icon: Wallet },
      { to: "/expenses", label: "Expenses", shortLabel: "Expenses", icon: Receipt },
      { to: "/payroll", label: "Payroll", shortLabel: "Payroll", icon: Banknote },
      { to: "/daily-records", label: "Daily records", shortLabel: "Records", icon: BookOpen },
      { to: "/reports", label: "Reports", shortLabel: "Reports", icon: BarChart3 },
    ],
  },
];

export const SETTINGS_ITEMS: readonly NavItem[] = [
  { to: "/settings", label: "Hospital", shortLabel: "Hospital", icon: Building2 },
  { to: "/settings/doctors", label: "Doctors", shortLabel: "Doctors", icon: Stethoscope },
  { to: "/settings/staff", label: "Staff", shortLabel: "Staff", icon: UsersRound },
  { to: "/settings/users", label: "Users", shortLabel: "Users", icon: UserRound },
];

/** Smallest set of primary destinations kept in the mobile bottom bar. */
export const MOBILE_PRIMARY_PATHS: readonly string[] = [
  "/queue",
  "/",
  "/doctor/queue",
  "/patients",
  "/labs",
  "/pharmacy",
  "/dashboard",
  "/invoices",
];

export const ALL_NAV_ITEMS: readonly NavItem[] = [
  ...NAV_SECTIONS.flatMap((section) => section.items),
  ...SETTINGS_ITEMS,
];
