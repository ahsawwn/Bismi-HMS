import {
  Banknote, BarChart3, BedDouble, BookOpen, Building2, CalendarClock, CalendarDays, ClipboardList, Clock4, Coins,
  Droplet, FlaskConical, Gauge, HandCoins, HeartPulse, Layers3, LayoutDashboard, ListChecks, MessageSquare, Moon, Pill,
  Printer, Receipt, Scissors, Settings2, Siren, Stethoscope, TestTubes, UserCheck, UserPlus, UserRound, Users, Wallet,
  type LucideIcon,
} from "lucide-react";

import type { Role } from "@/features/auth/schemas/authSchema";

export interface AppPage {
  /** The route; everything below it (`/visits/42`) belongs to this page too. */
  to: string;
  label: string;
  icon: LucideIcon;
}

export interface AppDef {
  id: string;
  label: string;
  icon: LucideIcon;
  /** Soft tile background + icon colour, light and dark. */
  color: string;
  description: string;
  /** First page the user may open is the app's home; two or more show as pills. */
  pages: readonly AppPage[];
  /** Only narrows who sees the tile. Access itself always comes from `canUserAccess`. */
  roles?: readonly Role[];
}

/** Single source for the home grid, dock, tab bar and page pills. Add new apps here. */
export const APPS: readonly AppDef[] = [
  {
    id: "reception", label: "Reception", icon: Building2, description: "Queue, tokens and the front desk",
    color: "bg-sky-100 text-sky-700 dark:bg-sky-500/20 dark:text-sky-300",
    pages: [
      { to: "/queue", label: "Today", icon: Gauge },
      { to: "/print-inbox", label: "Ready to Print", icon: Printer },
      { to: "/attendance", label: "Attendance", icon: UserCheck },
      { to: "/roster", label: "Duty Roster", icon: CalendarDays },
    ],
  },
  {
    id: "patients", label: "Patients", icon: Users, description: "Patient records and visits",
    color: "bg-indigo-100 text-indigo-700 dark:bg-indigo-500/20 dark:text-indigo-300",
    pages: [
      { to: "/patients", label: "Patients", icon: UserRound },
      { to: "/visits", label: "Visits", icon: ClipboardList },
    ],
  },
  {
    id: "doctor", label: "Doctor", icon: Stethoscope, description: "Doctor queue and consultations",
    color: "bg-teal-100 text-teal-700 dark:bg-teal-500/20 dark:text-teal-300",
    pages: [{ to: "/doctor/queue", label: "Doctor Queue", icon: Stethoscope }],
  },
  {
    id: "lab", label: "Lab", icon: FlaskConical, description: "Orders, results and the test catalog",
    color: "bg-violet-100 text-violet-700 dark:bg-violet-500/20 dark:text-violet-300",
    pages: [
      { to: "/labs", label: "Lab Queue", icon: FlaskConical },
      { to: "/labs/order", label: "Order Tests", icon: ClipboardList },
      { to: "/labs/intake", label: "New Lab Patient", icon: UserPlus },
      { to: "/labs/tests", label: "Test Catalog", icon: TestTubes },
      { to: "/labs/profiles", label: "Profiles", icon: Layers3 },
      { to: "/labs/dispatches", label: "External Lab", icon: Building2 },
      { to: "/lab/print-approvals", label: "Print Approvals", icon: Printer },
    ],
  },
  {
    id: "blood-bank", label: "Blood Bank", icon: Droplet, description: "Stock, donors and cross-match",
    color: "bg-red-100 text-red-700 dark:bg-red-500/20 dark:text-red-300",
    pages: [{ to: "/blood-bank", label: "Blood Bank", icon: Droplet }],
  },
  {
    id: "pharmacy", label: "Pharmacy", icon: Pill, description: "Stock, trolley and night pharmacy",
    color: "bg-emerald-100 text-emerald-700 dark:bg-emerald-500/20 dark:text-emerald-300",
    pages: [
      { to: "/pharmacy", label: "Main Pharmacy", icon: Pill },
      { to: "/pharmacy/trolley", label: "Emergency Trolley", icon: Siren },
      { to: "/pharmacy/night", label: "Night Pharmacy", icon: Moon },
    ],
  },
  {
    id: "iv-board", label: "IV Board", icon: HeartPulse, description: "Wards, beds and IV orders",
    color: "bg-pink-100 text-pink-700 dark:bg-pink-500/20 dark:text-pink-300",
    pages: [{ to: "/ipd", label: "IV Board", icon: BedDouble }],
  },
  {
    id: "ot", label: "Surgery / OT", icon: Scissors, description: "Theatre bookings and checklists",
    color: "bg-cyan-100 text-cyan-700 dark:bg-cyan-500/20 dark:text-cyan-300",
    pages: [{ to: "/ot", label: "Surgery / OT", icon: Scissors }],
  },
  {
    id: "tasks", label: "Tasks", icon: ListChecks, description: "Staff tasks and follow-ups",
    color: "bg-amber-100 text-amber-800 dark:bg-amber-500/20 dark:text-amber-300",
    pages: [{ to: "/tasks", label: "Tasks", icon: ListChecks }],
  },
  {
    id: "finance", label: "Finance", icon: Wallet, description: "Day book, payments and expenses",
    color: "bg-green-100 text-green-700 dark:bg-green-500/20 dark:text-green-300",
    pages: [
      { to: "/dashboard", label: "Dashboard", icon: LayoutDashboard },
      { to: "/daily-records", label: "Day Book", icon: BookOpen },
      { to: "/payments", label: "Payments", icon: HandCoins },
      { to: "/invoices", label: "Invoices", icon: ClipboardList },
      { to: "/expenses", label: "Expenses", icon: Receipt },
      { to: "/income", label: "Income", icon: Wallet },
      { to: "/payroll", label: "Payroll", icon: Banknote },
      { to: "/earnings", label: "Earnings", icon: Coins },
    ],
  },
  {
    id: "reports", label: "Reports", icon: BarChart3, description: "Printable hospital reports",
    color: "bg-orange-100 text-orange-700 dark:bg-orange-500/20 dark:text-orange-300",
    pages: [{ to: "/reports", label: "Reports", icon: BarChart3 }],
  },
  {
    id: "admin", label: "Admin", icon: Settings2, description: "Owner view, shifts and settings",
    color: "bg-slate-200 text-slate-700 dark:bg-slate-500/25 dark:text-slate-300",
    pages: [
      { to: "/owner", label: "Owner", icon: LayoutDashboard },
      { to: "/shifts", label: "Shifts", icon: Clock4 },
      { to: "/settings", label: "Settings", icon: Settings2 },
    ],
  },
  {
    id: "chat", label: "Chat", icon: MessageSquare, description: "Messages between staff",
    color: "bg-blue-100 text-blue-700 dark:bg-blue-500/20 dark:text-blue-300",
    pages: [{ to: "/chat", label: "Chat", icon: MessageSquare }],
  },
  {
    id: "my-roster", label: "My Roster", icon: CalendarClock, description: "Your own duty shifts",
    color: "bg-rose-100 text-rose-700 dark:bg-rose-500/20 dark:text-rose-300",
    roles: ["reception", "doctor", "lab", "pharmacy"],
    pages: [{ to: "/my-roster", label: "My Roster", icon: CalendarClock }],
  },
];
