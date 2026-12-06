import type { Capability } from "@/features/auth/schemas/authSchema";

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
