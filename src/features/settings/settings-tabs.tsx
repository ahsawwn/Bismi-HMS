import type { ReactNode } from "react";
import { Navigate } from "react-router-dom";
import {
  BadgeCheck, Banknote, BedDouble, Bell, Building2, Database, Droplet, FileUp, FlaskConical, Globe2, HandCoins, History, Info,
  KeyRound, Layers3, MonitorCog, LayoutTemplate, MonitorDown, MoonStar, PenLine, Pill, Scissors, Printer, ShieldCheck, Stethoscope,
  TestTubes, UserCheck, UserRound, UsersRound, type LucideIcon,
} from "lucide-react";

import { RolesSettings } from "@/features/roles/components/RolesSettings";
import { PermissionsSettings } from "@/features/permissions/components/PermissionsSettings";
import { DoctorsTable } from "@/features/doctors/components/DoctorsTable";
import { DoctorAccessCard } from "./components/DoctorAccessCard";
import { PrescriptionPrintCard } from "./components/PrescriptionPrintCard";
import { OpdVitalsSettingsCard } from "./components/OpdVitalsSettingsCard";
import { ImportPatientsTab } from "@/features/patients/components/import/ImportPatientsTab";
import { StaffTable } from "@/features/staff/components/StaffTable";
import { UsersTable } from "@/features/users/components/UsersTable";
import { AboutSettingsTab } from "./components/AboutSettingsTab";
import { AttendanceSettingsTab } from "./components/AttendanceSettingsTab";
import { AuditLogTable } from "./components/AuditLogTable";
import { BloodBankSettingsTab } from "./components/BloodBankSettingsTab";
import { BrandingSettingsTab } from "./components/BrandingSettingsTab";
import { OtSettingsTab } from "./components/OtSettingsTab";
import { BackupPanel } from "./components/BackupPanel";
import { ExternalLabsSettingsTab } from "./components/ExternalLabsSettingsTab";
import { FinanceSettingsTab } from "./components/FinanceSettingsTab";
import { HospitalSettingsTab } from "./components/HospitalSettingsTab";
import { InstallationSettingsTab } from "./components/InstallationSettingsTab";
import { IvCatalogSettingsTab } from "./components/IvCatalogSettingsTab";
import { LabProfilesSettingsTab } from "./components/LabProfilesSettingsTab";
import { LabSettingsTab } from "./components/LabSettingsTab";
import { NightPharmacySettingsTab } from "./components/NightPharmacySettingsTab";
import { PharmacySettingsTab } from "./components/PharmacySettingsTab";
import { PrintingSettings } from "./components/PrintingSettings";
import { ServerSettingsTab } from "./components/ServerSettingsTab";
import { ShiftDefinitions } from "./components/ShiftDefinitions";
import { WardsBedsSettingsTab } from "./components/WardsBedsSettingsTab";
import { DesktopGeneralTab } from "@/features/desktop/components/DesktopGeneralTab";
import { WhatsappSettingsCard } from "@/features/referrals/components/WhatsappSettingsCard";

export type SettingsGroup = "Hospital" | "Clinical" | "Lab & Pharmacy" | "Operations" | "System";

export const SETTINGS_GROUPS: readonly SettingsGroup[] = [
  "Hospital", "Clinical", "Lab & Pharmacy", "Operations", "System",
];

export interface SettingsTab {
  /** URL slug: the tab lives at /settings/:value. */
  value: string;
  group: SettingsGroup;
  label: string;
  icon: LucideIcon;
  title: string;
  description: string;
  content: ReactNode;
}

export const DEFAULT_SETTINGS_TAB = "hospital";

function tab(
  value: string, group: SettingsGroup, label: string, icon: LucideIcon,
  title: string, description: string, content: ReactNode,
): SettingsTab {
  return { value, group, label, icon, title, description, content };
}

export const SETTINGS_TABS: SettingsTab[] = [
  tab("hospital", "Hospital", "Hospital", Building2, "Hospital details",
    "Identity, branding and the business date cutover.", <HospitalSettingsTab />),
  tab("branding", "Hospital", "Branding", PenLine, "Branding",
    "Developer credit printed at the foot of generated documents.", <BrandingSettingsTab />),
  tab("installation", "Hospital", "Installation", MonitorDown, "Installation",
    "How this device runs the app and which server it talks to.", <InstallationSettingsTab />),
  tab("users", "Hospital", "Users", UserRound, "Users",
    "Accounts, roles, passwords and deactivation.", <UsersTable />),
  tab("roles", "Hospital", "Roles", ShieldCheck, "Roles",
    "Custom labels and capabilities within fixed safety profiles.", <RolesSettings />),
  tab("permissions", "Hospital", "Permissions", KeyRound, "Permissions",
    "Fine-grained permissions on top of roles: role defaults, user overrides and the audit trail.",
    <PermissionsSettings />),

  tab("doctors", "Clinical", "Doctors", Stethoscope, "Doctors",
    "Patient-record access, prescription printing and the doctor catalog with default fees.",
    <div className="space-y-4"><DoctorAccessCard /><OpdVitalsSettingsCard /><PrescriptionPrintCard /><DoctorsTable /></div>),
  tab("staff", "Clinical", "Staff", UsersRound, "Staff",
    "Employees and monthly salaries — deactivate, never delete.", <StaffTable />),
  tab("iv", "Clinical", "IV Catalog", BadgeCheck, "IV catalog",
    "Reference fluids and additives for IV notes.", <IvCatalogSettingsTab />),

  tab("lab", "Lab & Pharmacy", "Lab", FlaskConical, "Laboratory",
    "Report signatory, tests and reference ranges.", <LabSettingsTab />),
  tab("lab-profiles", "Lab & Pharmacy", "Lab Profiles", Layers3, "Lab profiles",
    "Group frequently ordered tests into reusable panels.", <LabProfilesSettingsTab />),
  tab("external-labs", "Lab & Pharmacy", "Tubes & External Lab", TestTubes, "Sample tubes and external lab",
    "Tube types for sample collection, and what the external lab charges per referral test.", <ExternalLabsSettingsTab />),
  tab("pharmacy", "Lab & Pharmacy", "Pharmacy", Pill, "Pharmacy",
    "The main pharmacy item catalog and the emergency trolley.", <PharmacySettingsTab />),
  tab("night-pharmacy", "Lab & Pharmacy", "Night Pharmacy", MoonStar, "Night pharmacy",
    "Night hours, auto open/close and the night item list.", <NightPharmacySettingsTab />),

  tab("blood-bank", "Lab & Pharmacy", "Blood Bank", Droplet, "Blood bank",
    "Second verification, reaction review, expiry warning and low-stock threshold.", <BloodBankSettingsTab />),
  tab("ot", "Lab & Pharmacy", "OT", Scissors, "Surgery / OT",
    "Safety checklist rule, procedure list, default anesthesia and booking-slip timings.", <OtSettingsTab />),

  tab("finance", "Operations", "Finance", HandCoins, "Finance",
    "Raast QR, wallet numbers and payment rules.", <FinanceSettingsTab />),
  tab("printing", "Operations", "Printing", Printer, "Printing & display",
    "Pick real Windows printers with live status, test print, and route every document kind.",
    <PrintingSettings />),
  tab("templates", "Operations", "Print Templates", LayoutTemplate, "Print templates",
    "Design A4 and A5 PDFs with pdfme, then verify before switching the engine.",
    <Navigate to="/settings/templates" replace />),
  tab("notifications", "Operations", "Notifications", Bell, "Notifications",
    "WhatsApp sharing of referral tests with the external lab (IDC).", <WhatsappSettingsCard />),
  tab("wards", "Operations", "Wards & Beds", BedDouble, "Wards & beds",
    "Indoor bed inventory used by the IPD board.", <WardsBedsSettingsTab />),
  tab("shifts", "Operations", "Shift Types", Banknote, "Shift types",
    "Labels and ordering for the operating day.", <ShiftDefinitions />),
  tab("attendance", "Operations", "Attendance", UserCheck, "Attendance",
    "QR check-in at reception, code timings and this PC's station name.", <AttendanceSettingsTab />),

  tab("general", "System", "General", MonitorCog, "General",
    "System tray, close button and auto-start for this PC.", <DesktopGeneralTab />),
  tab("data-import", "System", "Data Import", FileUp, "Data import",
    "Bring paper patient records in from a CSV file.", <ImportPatientsTab />),
  tab("backup", "System", "Backup", Database, "Backup & restore",
    "Consistent SQLite copies and safe restores.", <BackupPanel />),
  tab("audit", "System", "Audit Log", History, "Audit log",
    "Every consequential action with actor and timestamp.", <AuditLogTable />),
  tab("server", "System", "Server & LAN", Globe2, "Server & LAN",
    "Trusted-network access for phones and reception PCs.", <ServerSettingsTab />),
  tab("about", "System", "About", Info, "About",
    "Build details and update status.", <AboutSettingsTab />),
];

export function findSettingsTab(value: string | undefined): SettingsTab | undefined {
  return SETTINGS_TABS.find((t) => t.value === value);
}
