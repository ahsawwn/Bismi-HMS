import { useAuth } from "@/features/auth/providers/AuthProvider";
import { useDoctors } from "@/features/doctors/hooks/useDoctors";

/** Mirrors `gynec_service::access::is_gynec_specialty`; the server decides. */
export function isGynecSpecialty(...values: (string | null | undefined)[]): boolean {
  return values.some((value) => {
    const lower = value?.toLowerCase() ?? "";
    return lower.includes("gyn") || lower.includes("obst") || lower.includes("ob/") || lower.includes("obgyn");
  });
}

/** Whether to offer obstetric writes: admin, or a doctor whose specialty is gynec/OB. */
export function useGynecAccess() {
  const { user } = useAuth();
  const doctors = useDoctors();
  if (user?.role === "admin") return { canWrite: true };
  if (user?.role !== "doctor" || !user.doctorId) return { canWrite: false };
  const me = doctors.data?.find((doctor) => doctor.id === user.doctorId);
  return { canWrite: Boolean(me && isGynecSpecialty(me.specialty, me.specialtyDetail)) };
}
