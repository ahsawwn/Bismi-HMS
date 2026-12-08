import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";

import * as api from "../api/documentApi";

/** `["documents"]` is also invalidated by `fileDocument` after each filing. */
export const documentKeys = {
  all: ["documents"] as const,
  patient: (patientId: number) => [...documentKeys.all, "patient", patientId] as const,
  visit: (visitId: number) => [...documentKeys.all, "visit", visitId] as const,
};

export function usePatientDocuments(patientId: number) {
  return useQuery({
    queryKey: documentKeys.patient(patientId),
    queryFn: () => api.listPatientDocuments(patientId),
    enabled: patientId > 0,
  });
}

export function useVisitDocuments(visitId: number) {
  return useQuery({
    queryKey: documentKeys.visit(visitId),
    queryFn: () => api.listVisitDocuments(visitId),
    enabled: visitId > 0,
  });
}

export function useOpenDocument() {
  return useMutation({ mutationFn: api.openDocument });
}

export function useDeleteDocument() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: api.deleteDocument,
    onSuccess: () => queryClient.invalidateQueries({ queryKey: documentKeys.all }),
  });
}
