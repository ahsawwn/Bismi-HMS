import type { RoleProfile } from "@/features/auth/schemas/authSchema";

export const PERMISSION_ROLES: { role: RoleProfile; label: string }[] = [
  { role: "reception", label: "Reception" },
  { role: "doctor", label: "Doctor" },
  { role: "lab", label: "Lab" },
  { role: "pharmacy", label: "Pharmacy" },
  { role: "nurse", label: "Nurse" },
  { role: "cleaner", label: "Cleaner" },
  { role: "accountant", label: "Accountant" },
  { role: "admin", label: "Admin" },
];

const CATEGORY_LABELS: Record<string, string> = {
  patients: "Patients",
  billing: "Billing",
  lab: "Lab",
  pharmacy: "Pharmacy",
  clinical: "Clinical",
  bloodbank: "Blood bank",
  staff: "Staff & HR",
  chat: "Chat",
  admin: "Admin",
  reports: "Reports",
};

export function categoryLabel(category: string): string {
  return CATEGORY_LABELS[category] ?? category;
}

export function roleLabel(role: string): string {
  return PERMISSION_ROLES.find((entry) => entry.role === role)?.label ?? role;
}
