import type { ReactNode } from "react";
import {
  BadgeCheck,
  Banknote,
  BedDouble,
  Building2,
  Database,
  FlaskConical,
  Globe2,
  History,
  Info,
  LayoutTemplate,
  Pill,
  Printer,
  ShieldCheck,
  Stethoscope,
  UserRound,
  UsersRound,
  type LucideIcon,
} from "lucide-react";

import { RolesSettings } from "@/features/roles/components/RolesSettings";
import { DoctorsTable } from "@/features/doctors/components/DoctorsTable";
import { StaffTable } from "@/features/staff/components/StaffTable";
import { UsersTable } from "@/features/users/components/UsersTable";
import { AboutSettingsTab } from "./components/AboutSettingsTab";
import { AuditLogTable } from "./components/AuditLogTable";
import { BackupPanel } from "./components/BackupPanel";
import { HospitalSettingsTab } from "./components/HospitalSettingsTab";
import { IvCatalogSettingsTab } from "./components/IvCatalogSettingsTab";
import { LabSettingsTab } from "./components/LabSettingsTab";
import { PharmacySettingsTab } from "./components/PharmacySettingsTab";
import { PrintTemplatesTab } from "./components/PrintTemplatesTab";
import { PrintingSettings } from "./components/PrintingSettings";
import { ServerSettingsTab } from "./components/ServerSettingsTab";
import { ShiftDefinitions } from "./components/ShiftDefinitions";
import { WardsBedsSettingsTab } from "./components/WardsBedsSettingsTab";

export interface SettingsTab {
  value: string;
  label: string;
  icon: LucideIcon;
  title: string;
  description: string;
  content: ReactNode;
}

export const SETTINGS_TABS: SettingsTab[] = [
  {
    value: "hospital", label: "Hospital", icon: Building2,
    title: "Hospital details", description: "Identity, branding and the business date cutover.",
    content: <HospitalSettingsTab />,
  },
  {
    value: "users", label: "Users", icon: UserRound,
    title: "Users", description: "Accounts, roles, passwords and deactivation.",
    content: <UsersTable />,
  },
  {
    value: "doctors", label: "Doctors", icon: Stethoscope,
    title: "Doctors", description: "The doctor catalog and default consultation fees.",
    content: <DoctorsTable />,
  },
  {
    value: "staff", label: "Staff", icon: UsersRound,
    title: "Staff", description: "Employees and monthly salaries — deactivate, never delete.",
    content: <StaffTable />,
  },
  {
    value: "printing", label: "Printing", icon: Printer,
    title: "Printing & display", description: "Paper formats, receipt footer and waiting-screen text.",
    content: <PrintingSettings />,
  },
  {
    value: "templates", label: "Templates", icon: LayoutTemplate,
    title: "Print templates", description: "Design every PDF with pdfme, then reset back to the built-in layout.",
    content: <PrintTemplatesTab />,
  },
  {
    value: "lab", label: "Lab", icon: FlaskConical,
    title: "Laboratory", description: "Tests, profiles and reference ranges.",
    content: <LabSettingsTab />,
  },
  {
    value: "pharmacy", label: "Pharmacy", icon: Pill,
    title: "Pharmacy", description: "Main catalog and night-pharmacy stock defaults.",
    content: <PharmacySettingsTab />,
  },
  {
    value: "wards", label: "Wards & Beds", icon: BedDouble,
    title: "Wards & beds", description: "Indoor bed inventory used by the IPD board.",
    content: <WardsBedsSettingsTab />,
  },
  {
    value: "iv", label: "IV Catalog", icon: BadgeCheck,
    title: "IV catalog", description: "Reference fluids and additives for IV notes.",
    content: <IvCatalogSettingsTab />,
  },
  {
    value: "backup", label: "Backup", icon: Database,
    title: "Backup & restore", description: "Consistent SQLite copies and safe restores.",
    content: <BackupPanel />,
  },
  {
    value: "audit", label: "Audit Log", icon: History,
    title: "Audit log", description: "Every consequential action with actor and timestamp.",
    content: <AuditLogTable />,
  },
  {
    value: "server", label: "Server & LAN", icon: Globe2,
    title: "Server & LAN", description: "Trusted-network access for phones and reception PCs.",
    content: <ServerSettingsTab />,
  },
  {
    value: "about", label: "About", icon: Info,
    title: "About", description: "Build details and update status.",
    content: <AboutSettingsTab />,
  },
  {
    value: "roles", label: "Roles", icon: ShieldCheck,
    title: "Roles", description: "Custom labels and capabilities within fixed safety profiles.",
    content: <RolesSettings />,
  },
  {
    value: "shifts", label: "Shift types", icon: Banknote,
    title: "Shift types", description: "Labels and ordering for the operating day.",
    content: <ShiftDefinitions />,
  },
];
