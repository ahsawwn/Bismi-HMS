import type { Capability } from "@/features/auth/schemas/authSchema";

/**
 * Capabilities tied to a core daily workflow — removing one of these from a
 * role that currently has it needs the typed "REMOVE" confirmation in
 * Settings → Roles. Keep in sync with `Capability::CRITICAL` (role.rs).
 */
export const CRITICAL_CAPABILITIES: readonly Capability[] = [
  "consult",
  "queue",
  "prescriber",
  "duty",
];

export const CRITICAL_CAPABILITY_WORKFLOW: Partial<Record<Capability, string>> = {
  consult: "Doctors won't be able to complete consultations or close tokens.",
  queue: "Doctors won't be able to see or call patients from the queue.",
  prescriber: "Doctors won't be able to write prescriptions or order labs.",
  duty: "Doctors won't be able to toggle their on-duty status.",
};

export function isCriticalCapability(capability: Capability): boolean {
  return CRITICAL_CAPABILITIES.includes(capability);
}

export const CAPABILITY_LABELS: Record<Capability, string> = {
  authenticated: "Sign in",
  admin: "Administration",
  desk: "Front desk actions",
  finance: "Billing & finance",
  clinical_read: "Read clinical records",
  prescriber: "Orders & prescriptions",
  lab: "Lab work",
  lab_read: "Read lab orders",
  pharmacy: "Pharmacy stock",
  queue: "View queue",
  consult: "Consultations & calls",
  duty: "Doctor duty roster",
  doctor_read: "Doctor notifications",
  print_request: "Request print",
  nursing: "Ward nursing (vitals, notes, IV status)",
};
