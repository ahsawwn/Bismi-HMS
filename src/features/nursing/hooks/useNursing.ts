import { useQuery } from "@tanstack/react-query";

import { listAdmissionNotes, listOnDutyNurses, listVitals } from "../api/nursingApi";

export const nursingKeys = {
  all: ["nursing"] as const,
  vitals: (admissionId: number) => [...nursingKeys.all, "vitals", admissionId] as const,
  notes: (admissionId: number) => [...nursingKeys.all, "notes", admissionId] as const,
  onDuty: () => [...nursingKeys.all, "on-duty"] as const,
};

/** The ward nurse records from a phone; the desktop refreshes every 30s. */
export function useAdmissionVitals(admissionId: number) {
  return useQuery({
    queryKey: nursingKeys.vitals(admissionId),
    queryFn: () => listVitals(admissionId),
    refetchInterval: 30_000,
  });
}

export function useAdmissionNotes(admissionId: number) {
  return useQuery({
    queryKey: nursingKeys.notes(admissionId),
    queryFn: () => listAdmissionNotes(admissionId),
    refetchInterval: 30_000,
  });
}

/** Reception's home-visit nurse picker: on duty, not already out on one. */
export function useOnDutyNurses() {
  return useQuery({
    queryKey: nursingKeys.onDuty(),
    queryFn: listOnDutyNurses,
    refetchInterval: 30_000,
  });
}
