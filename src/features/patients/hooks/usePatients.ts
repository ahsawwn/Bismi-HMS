import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";

import {
  checkPatientIdentity,
  createPatient,
  getPatient,
  getPatientHistory,
  getPatientOpenVisit,
  importPatients,
  listRecentPatients,
  listPatients,
  searchPatients,
  updatePatient,
} from "../api/patientApi";
import type { ImportPatientRow } from "../schemas/patientHistorySchema";
import type { UpdatePatientInput } from "../schemas/patientSchema";
import { searchKeys } from "@/features/search/hooks/useGlobalSearch";

export const patientKeys = {
  all: ["patients"] as const,
  list: () => [...patientKeys.all, "list"] as const,
  search: (query: string) => [...patientKeys.all, "search", query] as const,
  detail: (id: number) => [...patientKeys.all, "detail", id] as const,
  // Under "visits" so money and visit changes refresh it (see query-invalidation).
  history: (id: number) => ["visits", "patient-history", id] as const,
  openVisit: (id: number) => ["visits", "patient-open", id] as const,
  identity: (cnic: string | null, phone: string | null, excludeId: number | null) =>
    [...patientKeys.all, "identity", cnic, phone, excludeId] as const,
  recent: (todayOnly: boolean) => [...patientKeys.all, "recent", todayOnly] as const,
};

export function usePatients() {
  return useQuery({ queryKey: patientKeys.list(), queryFn: listPatients });
}

export function useSearchPatients(query: string) {
  return useQuery({
    queryKey: patientKeys.search(query),
    queryFn: () => searchPatients(query),
    enabled: query.trim().length >= 2,
  });
}

export function usePatient(id: number) {
  return useQuery({
    queryKey: patientKeys.detail(id),
    queryFn: () => getPatient(id),
    enabled: Number.isFinite(id) && id > 0,
  });
}

export function usePatientHistory(id: number) {
  return useQuery({
    queryKey: patientKeys.history(id),
    queryFn: () => getPatientHistory(id),
    enabled: Number.isFinite(id) && id > 0,
  });
}

/** Today's open visit, read fresh each time a patient is picked at the desk. */
export function usePatientOpenVisit(id: number | null) {
  return useQuery({
    queryKey: patientKeys.openVisit(id ?? 0),
    queryFn: () => getPatientOpenVisit(id ?? 0),
    enabled: id !== null,
    staleTime: 0,
  });
}

/** Who already owns a complete CNIC or phone. */
export function useIdentityCheck(cnic: string | null, phone: string | null, excludeId: number | null) {
  return useQuery({
    queryKey: patientKeys.identity(cnic, phone, excludeId),
    queryFn: () => checkPatientIdentity(cnic, phone, excludeId),
    enabled: cnic !== null || phone !== null,
    staleTime: 0,
  });
}

export function useRecentPatients(todayOnly: boolean, enabled = true) {
  return useQuery({
    queryKey: patientKeys.recent(todayOnly),
    queryFn: () => listRecentPatients(todayOnly),
    enabled,
    staleTime: 0,
  });
}

export function useImportPatients() {
  const invalidate = useInvalidatePatients();
  return useMutation({
    mutationFn: (args: { rows: ImportPatientRow[]; dryRun: boolean }) =>
      importPatients(args.rows, args.dryRun),
    onSuccess: (_, { dryRun }) => {
      if (!dryRun) invalidate();
    },
  });
}

function useInvalidatePatients() {
  const queryClient = useQueryClient();
  return () => {
    void Promise.all([
      queryClient.invalidateQueries({ queryKey: patientKeys.all }),
      queryClient.invalidateQueries({ queryKey: searchKeys.all }),
    ]);
  };
}

export function useCreatePatient() {
  const invalidate = useInvalidatePatients();
  return useMutation({ mutationFn: createPatient, onSuccess: invalidate });
}

export function useUpdatePatient() {
  const invalidate = useInvalidatePatients();
  return useMutation({
    mutationFn: (args: { id: number; input: UpdatePatientInput }) =>
      updatePatient(args.id, args.input),
    onSuccess: invalidate,
  });
}
